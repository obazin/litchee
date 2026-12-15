//! The `/lichess` database: games played on `lichess.org`.

use reqwest::Method;
use serde::Serialize;

use super::{LichessExplorerResult, RatingGroup, join_csv, join_ratings};
use crate::client::LichessClient;
use crate::config::Host;
use crate::error::Result;
use crate::http;
use crate::model::{LichessSpeed, LichessVariantKey};

/// Serializable `/lichess` query. `speeds`/`ratings` are pre-joined.
#[derive(Debug, Default, Serialize)]
struct LichessQuery<'a> {
    fen: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    play: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    variant: Option<LichessVariantKey>,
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

/// Builder for a Lichess games lookup. Finish with [`send`](Self::send).
#[derive(Debug)]
pub struct LichessExplorerRequest<'a> {
    client: &'a LichessClient,
    query: LichessQuery<'a>,
}

impl<'a> LichessExplorerRequest<'a> {
    /// Creates the request builder for the position `fen`.
    pub(crate) fn new(client: &'a LichessClient, fen: &'a str) -> Self {
        Self {
            client,
            query: LichessQuery {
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

    /// Number of recent games to return (max 4).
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

    /// Executes the lookup. `GET /lichess`
    pub async fn send(self) -> Result<LichessExplorerResult> {
        let request = self
            .client
            .request(Method::GET, Host::OpeningExplorer, "/lichess")
            .query(&self.query);
        http::json(request, "LichessExplorerResult").await
    }
}

#[cfg(test)]
mod tests {
    use super::RatingGroup;
    use crate::client::LichessClient;
    use crate::model::LichessSpeed;

    /// A client with no config — enough to build request builders offline.
    fn client() -> LichessClient {
        LichessClient::builder().build().expect("client builds")
    }

    #[test]
    fn lichess_default_query_is_fen_only() {
        let client = client();
        let request = client.opening_explorer().lichess("thefen");
        assert_eq!(request.query.fen, "thefen");
        assert!(request.query.play.is_none() && request.query.speeds.is_none());
    }

    #[test]
    fn lichess_speeds_and_ratings_are_comma_joined() {
        let client = client();
        let request = client
            .opening_explorer()
            .lichess("f")
            .speeds(&[LichessSpeed::Blitz, LichessSpeed::Rapid])
            .ratings(&[RatingGroup::R1600, RatingGroup::R1800]);
        assert_eq!(request.query.speeds.as_deref(), Some("blitz,rapid"));
        assert_eq!(request.query.ratings.as_deref(), Some("1600,1800"));
    }

    #[test]
    fn empty_filters_are_omitted_but_play_is_kept() {
        let client = client();
        let request = client
            .opening_explorer()
            .lichess("f")
            .play("e2e4")
            .speeds(&[])
            .ratings(&[]);
        assert_eq!(request.query.play, Some("e2e4"));
        assert!(request.query.speeds.is_none() && request.query.ratings.is_none());
    }
}
