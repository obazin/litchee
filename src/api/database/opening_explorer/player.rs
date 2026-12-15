//! The `/player` database: a single player's games, streamed as NDJSON.

use futures_util::stream::BoxStream;
use reqwest::{Method, StatusCode};
use serde::Serialize;

use super::{LichessExplorerMode, LichessExplorerResult, join_csv};
use crate::client::LichessClient;
use crate::config::Host;
use crate::error::{ApiErrorKind, LichessError, Result};
use crate::http;
use crate::model::{LichessColor, LichessSpeed, LichessVariantKey};

/// Reclassifies a `503` from `GET /player` as the distinct
/// [`ApiErrorKind::ExplorerIndexingQueueFull`] (the spec's "indexing queue is
/// full, try again later") rather than a generic server failure.
fn map_queue_full(error: LichessError) -> LichessError {
    match error {
        LichessError::Api(api) if api.status == StatusCode::SERVICE_UNAVAILABLE => {
            LichessError::Api(api.with_kind(ApiErrorKind::ExplorerIndexingQueueFull))
        }
        other => other,
    }
}

/// Serializable `/player` query. `speeds`/`modes` are pre-joined.
#[derive(Debug, Default, Serialize)]
struct PlayerQuery<'a> {
    player: &'a str,
    color: LichessColor,
    #[serde(skip_serializing_if = "Option::is_none")]
    variant: Option<LichessVariantKey>,
    fen: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    play: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    speeds: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    modes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    since: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    until: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    moves: Option<u32>,
    #[serde(rename = "recentGames", skip_serializing_if = "Option::is_none")]
    recent_games: Option<u32>,
}

/// Builder for a player games lookup. Finish with [`stream`](Self::stream).
#[derive(Debug)]
pub struct PlayerExplorerRequest<'a> {
    client: &'a LichessClient,
    query: PlayerQuery<'a>,
}

impl<'a> PlayerExplorerRequest<'a> {
    /// Creates the request builder for `player` on `color` at position `fen`.
    pub(crate) fn new(
        client: &'a LichessClient,
        player: &'a str,
        color: LichessColor,
        fen: &'a str,
    ) -> Self {
        Self {
            client,
            query: PlayerQuery {
                player,
                color,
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

    /// Restrict to these game modes (empty = all).
    #[must_use]
    pub fn modes(mut self, modes: &[LichessExplorerMode]) -> Self {
        self.query.modes = join_csv(modes.iter().map(|mode| mode.as_str()));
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

    /// Number of recent games to return (max 8).
    #[must_use]
    pub fn recent_games(mut self, count: u32) -> Self {
        self.query.recent_games = Some(count);
        self
    }

    /// Executes the lookup, streaming results as they are computed (NDJSON).
    /// A full indexing queue fails with
    /// [`ApiErrorKind::ExplorerIndexingQueueFull`]. `GET /player`
    pub async fn stream(self) -> Result<BoxStream<'static, Result<LichessExplorerResult>>> {
        let request = self
            .client
            .request(Method::GET, Host::OpeningExplorer, "/player")
            .query(&self.query);
        http::stream(request, self.client.max_line_bytes())
            .await
            .map_err(map_queue_full)
    }
}

#[cfg(test)]
mod tests {
    use super::{LichessExplorerMode, map_queue_full};
    use crate::client::LichessClient;
    use crate::error::{ApiError, ApiErrorKind, LichessError};
    use crate::model::{LichessColor, LichessSpeed};
    use reqwest::StatusCode;

    /// A client with no config — enough to build request builders offline.
    fn client() -> LichessClient {
        LichessClient::builder().build().expect("client builds")
    }

    #[test]
    fn player_query_joins_speeds_and_modes() {
        let client = client();
        let request = client
            .opening_explorer()
            .player("bobby", LichessColor::Black, "f")
            .speeds(&[LichessSpeed::Bullet])
            .modes(&[LichessExplorerMode::Rated, LichessExplorerMode::Casual])
            .recent_games(5);
        assert_eq!(request.query.player, "bobby");
        assert_eq!(request.query.color, LichessColor::Black);
        assert_eq!(request.query.speeds.as_deref(), Some("bullet"));
        assert_eq!(request.query.modes.as_deref(), Some("rated,casual"));
        assert_eq!(request.query.recent_games, Some(5));
    }

    #[test]
    fn queue_full_reclassifies_only_a_503() {
        let kind_of =
            |status: StatusCode| match map_queue_full(ApiError::new(status, None, None).into()) {
                LichessError::Api(api) => api.kind,
                other => panic!("expected an API error, got {other:?}"),
            };
        assert_eq!(
            kind_of(StatusCode::SERVICE_UNAVAILABLE),
            ApiErrorKind::ExplorerIndexingQueueFull
        );
        assert_eq!(kind_of(StatusCode::BAD_GATEWAY), ApiErrorKind::Server);
    }
}
