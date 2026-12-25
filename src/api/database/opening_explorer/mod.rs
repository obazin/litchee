//! The Opening Explorer API: aggregate statistics for positions.
//!
//! Served from `explorer.lichess.org`. Reached through
//! [`LichessClient::opening_explorer`].
//!
//! Each database is its own request builder: [`MastersExplorerRequest`]
//! (`/masters`), [`LichessExplorerRequest`] (`/lichess`),
//! [`PlayerExplorerRequest`] (`/player`), and [`BroadcastsExplorerRequest`]
//! (`/broadcasts`). The shared position model ([`LichessExplorerResult`] and
//! its parts) lives here; broadcasts carry their own FIDE-oriented model.

mod broadcasts;
mod lichess;
mod masters;
mod player;

pub use broadcasts::{
    BroadcastsExplorerRequest, LichessBroadcastsExplorerGame, LichessBroadcastsExplorerGamePlayer,
    LichessBroadcastsExplorerMove, LichessBroadcastsExplorerResult,
};
pub use lichess::LichessExplorerRequest;
pub use masters::MastersExplorerRequest;
pub use player::PlayerExplorerRequest;

use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::client::LichessClient;
use crate::config::Host;
use crate::error::Result;
use crate::http;
use crate::model::{LichessColor, LichessSpeed};

/// A player-rating band the Lichess games and broadcasts explorers can be
/// filtered to. Each value is the inclusive lower bound of a band (`R0` =
/// below 1000, `R2500` = 2500 and above).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RatingGroup {
    /// Below 1000.
    R0,
    /// 1000–1199.
    R1000,
    /// 1200–1399.
    R1200,
    /// 1400–1599.
    R1400,
    /// 1600–1799.
    R1600,
    /// 1800–1999.
    R1800,
    /// 2000–2199.
    R2000,
    /// 2200–2499.
    R2200,
    /// 2500 and above.
    R2500,
}

impl RatingGroup {
    /// Every rating band, in ascending order — the full set the API accepts.
    pub const ALL: [RatingGroup; 9] = [
        RatingGroup::R0,
        RatingGroup::R1000,
        RatingGroup::R1200,
        RatingGroup::R1400,
        RatingGroup::R1600,
        RatingGroup::R1800,
        RatingGroup::R2000,
        RatingGroup::R2200,
        RatingGroup::R2500,
    ];

    /// The wire value (the band's lower bound), e.g. `1600`.
    #[must_use]
    pub fn as_u16(self) -> u16 {
        match self {
            RatingGroup::R0 => 0,
            RatingGroup::R1000 => 1000,
            RatingGroup::R1200 => 1200,
            RatingGroup::R1400 => 1400,
            RatingGroup::R1600 => 1600,
            RatingGroup::R1800 => 1800,
            RatingGroup::R2000 => 2000,
            RatingGroup::R2200 => 2200,
            RatingGroup::R2500 => 2500,
        }
    }

    /// Parses a band from its wire value, or `None` if it isn't a valid bucket.
    #[must_use]
    pub fn from_u16(value: u16) -> Option<Self> {
        Self::ALL.into_iter().find(|group| group.as_u16() == value)
    }
}

/// A game mode the player explorer can be filtered to, and the `mode` of a
/// Lichess-database game reference ([`LichessExplorerGame::mode`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum LichessExplorerMode {
    /// Casual (unrated) games.
    Casual,
    /// Rated games.
    Rated,
}

impl LichessExplorerMode {
    /// The wire representation, `"casual"` or `"rated"`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            LichessExplorerMode::Casual => "casual",
            LichessExplorerMode::Rated => "rated",
        }
    }
}

/// The former name of [`LichessExplorerMode`], kept so code written against
/// it still compiles.
#[deprecated(
    since = "0.2.6",
    note = "renamed to `LichessExplorerMode`: every type decoded from the API carries the `Lichess` prefix"
)]
pub type ExplorerMode = LichessExplorerMode;

/// Comma-joins string parts into the wire form, or `None` when there are none
/// (an empty filter means "no restriction", so the param is omitted). Borrows
/// the parts, so `&'static str` enum encodings are joined without a per-element
/// allocation.
pub(super) fn join_csv<'s>(parts: impl Iterator<Item = &'s str>) -> Option<String> {
    let joined = parts.collect::<Vec<_>>().join(",");
    (!joined.is_empty()).then_some(joined)
}

/// Comma-joins rating bands into the wire form, or `None` when there are none.
pub(super) fn join_ratings(ratings: &[RatingGroup]) -> Option<String> {
    let values: Vec<String> = ratings
        .iter()
        .map(|rating| rating.as_u16().to_string())
        .collect();
    join_csv(values.iter().map(String::as_str))
}

/// Accessor for the Opening Explorer API.
#[derive(Debug)]
pub struct OpeningExplorerApi<'a> {
    client: &'a LichessClient,
}

impl<'a> OpeningExplorerApi<'a> {
    /// Binds the accessor to a client.
    pub(crate) fn new(client: &'a LichessClient) -> Self {
        Self { client }
    }

    /// Looks up a position in the masters database. `GET /masters`
    ///
    /// Returns a builder; refine it (date range, counts) and finish with
    /// [`MastersExplorerRequest::send`].
    #[must_use]
    pub fn masters(&self, fen: &'a str) -> MastersExplorerRequest<'a> {
        MastersExplorerRequest::new(self.client, fen)
    }

    /// Looks up a position in the Lichess games database. `GET /lichess`
    ///
    /// Returns a builder; refine it (speeds, ratings, date range, …) and finish
    /// with [`LichessExplorerRequest::send`].
    #[must_use]
    pub fn lichess(&self, fen: &'a str) -> LichessExplorerRequest<'a> {
        LichessExplorerRequest::new(self.client, fen)
    }

    /// Streams a player's opening statistics for a position. `GET /player`
    ///
    /// Returns a builder; refine it (variant, speeds, modes, …) and finish with
    /// [`PlayerExplorerRequest::stream`].
    #[must_use]
    pub fn player(
        &self,
        player: &'a str,
        color: LichessColor,
        fen: &'a str,
    ) -> PlayerExplorerRequest<'a> {
        PlayerExplorerRequest::new(self.client, player, color, fen)
    }

    /// Looks up a position in the broadcasts database (experimental).
    /// `GET /broadcasts`
    ///
    /// Over-the-board games relayed by Lichess broadcasts. Returns a builder;
    /// refine it (FIDE player, speeds, ratings, …) and finish with
    /// [`BroadcastsExplorerRequest::send`].
    #[must_use]
    pub fn broadcasts(&self, fen: &'a str) -> BroadcastsExplorerRequest<'a> {
        BroadcastsExplorerRequest::new(self.client, fen)
    }

    /// Downloads a master game as PGN. `GET /masters/pgn/{gameId}`
    pub async fn masters_pgn(&self, game_id: &str) -> Result<String> {
        let path = format!("/masters/pgn/{}", http::segment(game_id));
        let request = self
            .client
            .request(Method::GET, Host::OpeningExplorer, &path);
        http::text(request).await
    }
}

impl LichessClient {
    /// Opening Explorer API (`explorer.lichess.org`).
    #[must_use]
    pub fn opening_explorer(&self) -> OpeningExplorerApi<'_> {
        OpeningExplorerApi::new(self)
    }
}

/// The opening identified for a position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessExplorerOpening {
    /// The ECO code.
    pub eco: String,
    /// The opening name.
    pub name: String,
}

/// A player in an opening-explorer game reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessExplorerGamePlayer {
    /// The player's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The player's title, if any (e.g. `GM`, `WIM`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The player's rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u32>,
}

/// A reference to a game in the opening explorer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessExplorerGame {
    /// The game id.
    pub id: String,
    /// The path of the game on `lichess.org` (e.g. `/game/{id}`, or
    /// `/import/master/{id}/white` for masters games).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The move leading to this game (in top/recent game lists).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uci: Option<String>,
    /// The winner, if any.
    #[serde(default)]
    pub winner: Option<LichessColor>,
    /// Whether the game was rated or casual (Lichess-database games only;
    /// absent for masters games).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<LichessExplorerMode>,
    /// The time-control speed (Lichess-database games only; absent for
    /// masters games).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<LichessSpeed>,
    /// The white player.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub white: Option<LichessExplorerGamePlayer>,
    /// The black player.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub black: Option<LichessExplorerGamePlayer>,
    /// The year the game was played.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<u32>,
    /// The month the game was played.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub month: Option<String>,
    /// The `Event` PGN tag (masters games; `None` if unknown).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
    /// The `Site` PGN tag (masters games; `None` if unknown).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
    /// The `Round` PGN tag (masters games; `None` if unknown).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round: Option<String>,
}

/// One month of a position's game counts, returned in
/// [`LichessExplorerResult::history`] when requested with `history(true)`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessExplorerHistoryMonth {
    /// The month, as `YYYY-MM`.
    pub month: String,
    /// Number of games White won that month.
    pub white: u64,
    /// Number of drawn games that month.
    pub draws: u64,
    /// Number of games Black won that month.
    pub black: u64,
}

/// A candidate move with its aggregate statistics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessExplorerMove {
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
    /// The average rating of games with this move.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub average_rating: Option<u32>,
    /// A sample game with this move.
    #[serde(default)]
    pub game: Option<LichessExplorerGame>,
    /// The average rating of the player's opponents (player database only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub average_opponent_rating: Option<u32>,
    /// The player's performance rating (player database only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performance: Option<u32>,
    /// The opening after this move, if named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opening: Option<LichessExplorerOpening>,
}

/// The opening-explorer result for a position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessExplorerResult {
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
    pub moves: Vec<LichessExplorerMove>,
    /// Notable games from this position.
    #[serde(default)]
    pub top_games: Vec<LichessExplorerGame>,
    /// Recent games from this position (Lichess/player databases).
    #[serde(default)]
    pub recent_games: Vec<LichessExplorerGame>,
    /// Month-by-month game counts. `Some` only when the Lichess-database
    /// lookup was sent with `history(true)`; `None` otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history: Option<Vec<LichessExplorerHistoryMonth>>,
    /// How many requests are ahead in the indexing queue (player database only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue_position: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_explorer_result() {
        let json = r#"{"opening":{"eco":"B01","name":"Scandinavian"},
            "white":100,"draws":40,"black":60,
            "moves":[{"uci":"e2e4","san":"e4","white":50,"draws":20,"black":30,
                      "averageRating":2400}],
            "topGames":[{"id":"g","url":"/game/g","uci":"e2e4","winner":"white",
                         "mode":"rated","speed":"blitz","year":2020,
                         "month":"2020-05",
                         "white":{"name":"A","title":"GM","rating":2700}}]}"#;
        let result: LichessExplorerResult = serde_json::from_str(json).unwrap();
        assert_eq!(result.white, 100);
        assert_eq!(result.moves[0].average_rating, Some(2400));
        let game = &result.top_games[0];
        assert_eq!(game.url.as_deref(), Some("/game/g"));
        assert_eq!(game.winner, Some(LichessColor::White));
        assert_eq!(game.mode, Some(LichessExplorerMode::Rated));
        assert_eq!(game.month.as_deref(), Some("2020-05"));
        assert_eq!(result.history, None);
    }

    #[test]
    fn parses_masters_game_pgn_tags() {
        let json = r#"{"white":1,"draws":0,"black":0,"moves":[],
            "topGames":[{"id":"g","url":"/import/master/g/white","winner":null,
                         "year":1972,"event":"World Championship",
                         "site":"Reykjavik","round":"6"}]}"#;
        let result: LichessExplorerResult = serde_json::from_str(json).unwrap();
        let game = &result.top_games[0];
        assert_eq!(game.event.as_deref(), Some("World Championship"));
        assert_eq!(game.site.as_deref(), Some("Reykjavik"));
        assert_eq!(game.round.as_deref(), Some("6"));
    }

    #[test]
    fn explorer_mode_as_str_matches_its_serde_form() {
        for mode in [LichessExplorerMode::Casual, LichessExplorerMode::Rated] {
            let serialized = serde_json::to_string(&mode).unwrap();
            assert_eq!(serialized, format!("\"{}\"", mode.as_str()));
            assert_eq!(
                serde_json::from_str::<LichessExplorerMode>(&serialized).unwrap(),
                mode
            );
        }
    }

    #[test]
    fn join_csv_omits_empty_and_comma_joins() {
        assert_eq!(join_csv(std::iter::empty()), None);
        assert_eq!(
            join_csv(["a", "b", "c"].into_iter()),
            Some("a,b,c".to_owned())
        );
    }

    #[test]
    fn join_ratings_uses_band_lower_bounds() {
        assert_eq!(join_ratings(&[]), None);
        assert_eq!(
            join_ratings(&[RatingGroup::R1600, RatingGroup::R1800]),
            Some("1600,1800".to_owned())
        );
    }

    #[test]
    fn rating_group_round_trips() {
        for group in RatingGroup::ALL {
            assert_eq!(RatingGroup::from_u16(group.as_u16()), Some(group));
        }
        assert_eq!(RatingGroup::from_u16(1234), None);
    }

    #[test]
    fn explorer_mode_wire_values() {
        assert_eq!(LichessExplorerMode::Casual.as_str(), "casual");
        assert_eq!(LichessExplorerMode::Rated.as_str(), "rated");
    }

    #[test]
    #[allow(deprecated)] // the former name must keep working until it is removed
    fn former_mode_name_still_resolves() {
        let mode: ExplorerMode = ExplorerMode::Rated;
        assert_eq!(mode, LichessExplorerMode::Rated);
    }
}
