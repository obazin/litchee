//! The `/broadcasts` database (experimental): over-the-board games relayed by
//! [Lichess broadcasts](https://lichess.org/broadcast).
//!
//! Ratings are those of the broadcasts, mostly FIDE ratings. With a FIDE
//! [`player`](BroadcastsExplorerRequest::player) and
//! [`color`](BroadcastsExplorerRequest::color), only that player's games are
//! returned and moves carry the opponents' average rating and the player's
//! performance instead of the movers' average rating.

use reqwest::Method;
use serde::{Deserialize, Serialize};

use super::{
    LichessExplorerHistoryMonth, LichessExplorerOpening, RatingGroup, join_csv, join_ratings,
};
use crate::client::LichessClient;
use crate::config::Host;
use crate::error::Result;
use crate::http;
use crate::model::{LichessColor, LichessSpeed, LichessVariantKey};

/// Serializable `/broadcasts` query. `speeds`/`ratings` are pre-joined.
#[derive(Debug, Default, Serialize)]
struct BroadcastsQuery<'a> {
    fen: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    play: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    variant: Option<LichessVariantKey>,
    #[serde(skip_serializing_if = "Option::is_none")]
    player: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    color: Option<LichessColor>,
    #[serde(skip_serializing_if = "Option::is_none")]
    speeds: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ratings: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    since: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    until: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    moves: Option<u32>,
    #[serde(rename = "topGames", skip_serializing_if = "Option::is_none")]
    top_games: Option<u32>,
    #[serde(rename = "recentGames", skip_serializing_if = "Option::is_none")]
    recent_games: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    history: Option<bool>,
}

/// Builder for a broadcasts-database lookup. Finish with [`send`](Self::send).
#[derive(Debug)]
pub struct BroadcastsExplorerRequest<'a> {
    client: &'a LichessClient,
    query: BroadcastsQuery<'a>,
}

impl<'a> BroadcastsExplorerRequest<'a> {
    /// Creates the request builder for the position `fen`.
    pub(crate) fn new(client: &'a LichessClient, fen: &'a str) -> Self {
        Self {
            client,
            query: BroadcastsQuery {
                fen,
                ..Default::default()
            },
        }
    }

    /// Comma-separated UCI moves to apply to `fen` before the lookup.
    #[must_use]
    pub fn play(mut self, play: &'a str) -> Self {
        self.query.play = Some(play);
        self
    }

    /// Chess variant (defaults to standard when unset).
    #[must_use]
    pub fn variant(mut self, variant: LichessVariantKey) -> Self {
        self.query.variant = Some(variant);
        self
    }

    /// FIDE id of a player: only their games are included (pair with
    /// [`color`](Self::color)).
    #[must_use]
    pub fn player(mut self, fide_id: u32) -> Self {
        self.query.player = Some(fide_id);
        self
    }

    /// Color of [`player`](Self::player) in the games to include.
    #[must_use]
    pub fn color(mut self, color: LichessColor) -> Self {
        self.query.color = Some(color);
        self
    }

    /// Restrict to these game speeds (empty = all).
    #[must_use]
    pub fn speeds(mut self, speeds: &[LichessSpeed]) -> Self {
        self.query.speeds = join_csv(speeds.iter().map(|speed| speed.as_str()));
        self
    }

    /// Restrict to these rating bands (empty = all).
    #[must_use]
    pub fn ratings(mut self, ratings: &[RatingGroup]) -> Self {
        self.query.ratings = join_ratings(ratings);
        self
    }

    /// Only games from this `YYYY-MM` or later (bare `YYYY` means January).
    #[must_use]
    pub fn since(mut self, since: &'a str) -> Self {
        self.query.since = Some(since);
        self
    }

    /// Only games from this `YYYY-MM` or earlier (bare `YYYY` means December).
    #[must_use]
    pub fn until(mut self, until: &'a str) -> Self {
        self.query.until = Some(until);
        self
    }

    /// Number of most-common moves to return.
    #[must_use]
    pub fn moves(mut self, moves: u32) -> Self {
        self.query.moves = Some(moves);
        self
    }

    /// Number of top games to return (max 4).
    #[must_use]
    pub fn top_games(mut self, count: u32) -> Self {
        self.query.top_games = Some(count);
        self
    }

    /// Number of recent games to return (max 4, or 8 depending on query).
    #[must_use]
    pub fn recent_games(mut self, count: u32) -> Self {
        self.query.recent_games = Some(count);
        self
    }

    /// Whether to include the month-by-month history.
    #[must_use]
    pub fn history(mut self, history: bool) -> Self {
        self.query.history = Some(history);
        self
    }

    /// Executes the lookup. `GET /broadcasts`
    pub async fn send(self) -> Result<LichessBroadcastsExplorerResult> {
        let request = self
            .client
            .request(Method::GET, Host::OpeningExplorer, "/broadcasts")
            .query(&self.query);
        http::json(request, "LichessBroadcastsExplorerResult").await
    }
}

/// A player in a broadcasts game reference. Ratings are mostly FIDE ratings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcastsExplorerGamePlayer {
    /// The player's name.
    pub name: String,
    /// The player's title, if any (e.g. `GM`, `WIM`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The player's FIDE id, if known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fide_id: Option<u32>,
    /// The player's rating, if known (mostly FIDE ratings).
    #[serde(default)]
    pub rating: Option<u32>,
}

/// A reference to an over-the-board game relayed by a Lichess broadcast.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcastsExplorerGame {
    /// The move leading to this game (in top/recent game lists).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uci: Option<String>,
    /// The path of the game on `lichess.org`.
    pub url: String,
    /// The winner, if any.
    #[serde(default)]
    pub winner: Option<LichessColor>,
    /// The time-control speed, if it could be determined from the broadcast.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<LichessSpeed>,
    /// The white player.
    pub white: LichessBroadcastsExplorerGamePlayer,
    /// The black player.
    pub black: LichessBroadcastsExplorerGamePlayer,
    /// The year the game was played.
    pub year: u32,
    /// The month the game was played, if known.
    #[serde(default)]
    pub month: Option<String>,
    /// The `Event` PGN tag, `None` if unknown.
    #[serde(default)]
    pub event: Option<String>,
    /// The `Site` PGN tag, `None` if unknown.
    #[serde(default)]
    pub site: Option<String>,
    /// The `Round` PGN tag, `None` if unknown.
    #[serde(default)]
    pub round: Option<String>,
    /// The name of the broadcast this game was relayed by.
    pub broadcast_name: String,
}

/// A candidate move with its broadcasts statistics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcastsExplorerMove {
    /// The move in UCI notation.
    pub uci: String,
    /// The move in SAN notation.
    pub san: String,
    /// Number of games White won.
    pub white: u64,
    /// Number of drawn games.
    pub draws: u64,
    /// Number of games Black won.
    pub black: u64,
    /// Average rating of the players making the move (unless a FIDE `player`
    /// filter is given).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub average_rating: Option<u32>,
    /// Average rating of the opponents of the filtered FIDE `player`, if given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub average_opponent_rating: Option<u32>,
    /// Performance rating of the filtered FIDE `player`, if given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performance: Option<u32>,
    /// A sample game with this move, if any.
    #[serde(default)]
    pub game: Option<LichessBroadcastsExplorerGame>,
    /// The opening after this move, if named.
    #[serde(default)]
    pub opening: Option<LichessExplorerOpening>,
}

/// The broadcasts-explorer result for a position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcastsExplorerResult {
    /// The identified opening, if any.
    #[serde(default)]
    pub opening: Option<LichessExplorerOpening>,
    /// Number of games White won from this position.
    pub white: u64,
    /// Number of drawn games.
    pub draws: u64,
    /// Number of games Black won.
    pub black: u64,
    /// Candidate moves, most popular first.
    #[serde(default)]
    pub moves: Vec<LichessBroadcastsExplorerMove>,
    /// Notable games from this position.
    #[serde(default)]
    pub top_games: Vec<LichessBroadcastsExplorerGame>,
    /// Recent games from this position.
    #[serde(default)]
    pub recent_games: Vec<LichessBroadcastsExplorerGame>,
    /// Month-by-month game counts. `Some` only when the lookup was sent with
    /// `history(true)`; `None` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history: Option<Vec<LichessExplorerHistoryMonth>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A client with no config — enough to build request builders offline.
    fn client() -> LichessClient {
        LichessClient::builder().build().expect("client builds")
    }

    #[test]
    fn broadcasts_query_carries_player_color_and_filters() {
        let client = client();
        let request = client
            .opening_explorer()
            .broadcasts("f")
            .player(1_503_014)
            .color(LichessColor::White)
            .speeds(&[LichessSpeed::Classical])
            .ratings(&[RatingGroup::R2500]);
        assert_eq!(request.query.player, Some(1_503_014));
        assert_eq!(request.query.color, Some(LichessColor::White));
        assert_eq!(request.query.speeds.as_deref(), Some("classical"));
        assert_eq!(request.query.ratings.as_deref(), Some("2500"));
    }

    #[test]
    fn broadcasts_default_query_is_fen_only() {
        let client = client();
        let request = client.opening_explorer().broadcasts("thefen");
        assert_eq!(request.query.fen, "thefen");
        assert!(request.query.player.is_none() && request.query.color.is_none());
    }

    #[test]
    fn broadcasts_carries_variant_dates_moves_and_counts() {
        let client = client();
        let request = client
            .opening_explorer()
            .broadcasts("f")
            .play("e2e4")
            .variant(LichessVariantKey::Standard)
            .since("2015-01")
            .until("2020-12")
            .moves(10)
            .top_games(4)
            .recent_games(4);
        assert_eq!(request.query.play, Some("e2e4"));
        assert_eq!(request.query.variant, Some(LichessVariantKey::Standard));
        assert_eq!(request.query.since, Some("2015-01"));
        assert_eq!(request.query.until, Some("2020-12"));
        assert_eq!(request.query.moves, Some(10));
        assert_eq!(
            (request.query.top_games, request.query.recent_games),
            (Some(4), Some(4))
        );
    }

    const RESULT: &str = concat!(
        r#"{"opening":null,"white":5,"draws":3,"black":2,"moves":[{"uci":"e2e4","#,
        r#""san":"e4","white":5,"draws":3,"black":2,"averageOpponentRating":2700,"#,
        r#""performance":2850,"game":{"url":"/x","winner":"white","speed":"classical","#,
        r#""white":{"name":"Carlsen","title":"GM","fideId":1503014,"rating":2839},"#,
        r#""black":{"name":"Nepo","rating":null},"year":2021,"month":"2021-11","#,
        r#""event":"WCC","site":"Dubai","round":"6","broadcastName":"WCC 2021"},"#,
        r#""opening":null}],"topGames":[{"uci":"g1f3","url":"/y","winner":null,"#,
        r#""white":{"name":"A","rating":2500},"black":{"name":"B","rating":2400},"#,
        r#""year":2020,"month":null,"event":null,"site":null,"round":null,"#,
        r#""broadcastName":"Tata"}],"recentGames":[]}"#
    );

    #[test]
    fn parses_broadcasts_result() {
        let result: LichessBroadcastsExplorerResult = serde_json::from_str(RESULT).unwrap();
        assert_eq!(result.white, 5);
        let candidate = &result.moves[0];
        assert_eq!(candidate.average_opponent_rating, Some(2700));
        assert_eq!(candidate.performance, Some(2850));
        let game = candidate.game.as_ref().unwrap();
        assert_eq!(game.broadcast_name, "WCC 2021");
        assert_eq!(game.white.fide_id, Some(1_503_014));
        assert_eq!(game.black.rating, None);
        assert_eq!(result.top_games[0].uci.as_deref(), Some("g1f3"));
    }
}
