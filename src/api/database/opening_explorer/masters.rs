//! The `/masters` database: a curated collection of master-level games.

use reqwest::Method;
use serde::Serialize;

use super::LichessExplorerResult;
use crate::client::LichessClient;
use crate::config::Host;
use crate::error::Result;
use crate::http;

/// Serializable `/masters` query. `since`/`until` are `YYYY-MM` or `YYYY`
/// calendar bounds (`YYYY` means January / December of that year).
#[derive(Debug, Default, Serialize)]
struct MastersQuery<'a> {
    fen: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    play: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    since: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    until: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    moves: Option<u32>,
    #[serde(rename = "topGames", skip_serializing_if = "Option::is_none")]
    top_games: Option<u32>,
}

/// Builder for a masters-database lookup. Finish with [`send`](Self::send).
#[derive(Debug)]
pub struct MastersExplorerRequest<'a> {
    client: &'a LichessClient,
    query: MastersQuery<'a>,
}

impl<'a> MastersExplorerRequest<'a> {
    /// Creates the request builder for the position `fen`.
    pub(crate) fn new(client: &'a LichessClient, fen: &'a str) -> Self {
        Self {
            client,
            query: MastersQuery {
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

    /// Number of top games to return (max 15).
    #[must_use]
    pub fn top_games(mut self, count: u32) -> Self {
        self.query.top_games = Some(count);
        self
    }

    /// Executes the lookup. `GET /masters`
    pub async fn send(self) -> Result<LichessExplorerResult> {
        let request = self
            .client
            .request(Method::GET, Host::OpeningExplorer, "/masters")
            .query(&self.query);
        http::json(request, "LichessExplorerResult").await
    }
}

#[cfg(test)]
mod tests {
    use crate::client::LichessClient;

    /// A client with no config — enough to build request builders offline.
    fn client() -> LichessClient {
        LichessClient::builder().build().expect("client builds")
    }

    #[test]
    fn masters_query_uses_month_or_year_bounds() {
        let client = client();
        let request = client
            .opening_explorer()
            .masters("f")
            .since("1952")
            .until("2020-06")
            .top_games(15);
        assert_eq!(request.query.since, Some("1952"));
        assert_eq!(request.query.until, Some("2020-06"));
        assert_eq!(request.query.top_games, Some(15));
    }
}
