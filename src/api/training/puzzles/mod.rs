//! The Puzzles API: daily puzzle, lookups, the next puzzle, and activity.
//!
//! Reached through [`LichessClient::puzzles`].

use futures_util::stream::BoxStream;
use reqwest::Method;
use serde::Serialize;

use crate::client::LichessClient;
use crate::config::Host;
use crate::error::Result;
use crate::http;
use crate::model::LichessColor;

mod model;

pub use model::{
    LichessPuzzle, LichessPuzzleActivity, LichessPuzzleAndGame, LichessPuzzleAngle,
    LichessPuzzleBatch, LichessPuzzleDashboard, LichessPuzzleGame, LichessPuzzleGlicko,
    LichessPuzzlePerf, LichessPuzzlePerformance, LichessPuzzlePlayer, LichessPuzzleRacePlayer,
    LichessPuzzleRaceResults, LichessPuzzleRacer, LichessPuzzleReplay, LichessPuzzleReplayProgress,
    LichessPuzzleRound, LichessPuzzleSolution, LichessPuzzleSolveResponse,
    LichessPuzzleThemeResults, LichessRacePuzzle, LichessStormDashboard, LichessStormDay,
    LichessStormHighScores,
};

/// Accessor for the Puzzles API.
#[derive(Debug)]
pub struct PuzzlesApi<'a> {
    client: &'a LichessClient,
}

/// Query parameters for the next puzzle.
#[derive(Debug, Default, Serialize)]
struct NextQuery<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    angle: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    difficulty: Option<PuzzleDifficulty>,
    #[serde(skip_serializing_if = "Option::is_none")]
    color: Option<LichessColor>,
}

/// Query parameters for puzzle activity.
#[derive(Debug, Default, Serialize)]
struct ActivityQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    max: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    before: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    since: Option<i64>,
}

impl<'a> PuzzlesApi<'a> {
    /// Binds the accessor to a client.
    pub(crate) fn new(client: &'a LichessClient) -> Self {
        Self { client }
    }

    /// Gets the daily puzzle. `GET /api/puzzle/daily`
    pub async fn daily(&self) -> Result<LichessPuzzleAndGame> {
        let request = self
            .client
            .request(Method::GET, Host::Default, "/api/puzzle/daily");
        http::json(request, "LichessPuzzleAndGame").await
    }

    /// Gets a puzzle by id. `GET /api/puzzle/{id}`
    pub async fn get(&self, id: &str) -> Result<LichessPuzzleAndGame> {
        let path = format!("/api/puzzle/{}", http::segment(id));
        let request = self.client.request(Method::GET, Host::Default, &path);
        http::json(request, "LichessPuzzleAndGame").await
    }

    /// Gets a new puzzle, optionally filtered by theme, difficulty, and color.
    ///
    /// `GET /api/puzzle/next`
    pub async fn next(
        &self,
        angle: Option<&str>,
        difficulty: Option<PuzzleDifficulty>,
        color: Option<LichessColor>,
    ) -> Result<LichessPuzzleAndGame> {
        let query = NextQuery {
            angle,
            difficulty,
            color,
        };
        let request = self
            .client
            .request(Method::GET, Host::Default, "/api/puzzle/next")
            .query(&query);
        http::json(request, "LichessPuzzleAndGame").await
    }

    /// Streams the authenticated user's puzzle activity, most recent first.
    ///
    /// `before`/`since` bound the window by timestamp (ms). Requires the
    /// `puzzle:read` scope. `GET /api/puzzle/activity`
    pub async fn activity(
        &self,
        max: Option<u32>,
        before: Option<i64>,
        since: Option<i64>,
    ) -> Result<BoxStream<'static, Result<LichessPuzzleActivity>>> {
        let request = self
            .client
            .request(Method::GET, Host::Default, "/api/puzzle/activity")
            .query(&ActivityQuery { max, before, since });
        http::stream(request, self.client.max_line_bytes()).await
    }

    /// Gets a batch of puzzles for the given angle (theme/opening).
    ///
    /// `difficulty` and `color` tune the selection. `GET /api/puzzle/batch/{angle}`
    pub async fn batch(
        &self,
        angle: &str,
        nb: u32,
        difficulty: Option<PuzzleDifficulty>,
        color: Option<LichessColor>,
    ) -> Result<LichessPuzzleBatch> {
        let path = format!("/api/puzzle/batch/{}", http::segment(angle));
        let request = self
            .client
            .request(Method::GET, Host::Default, &path)
            .query(&[("nb", nb)])
            .query(&[("difficulty", difficulty)])
            .query(&[("color", color)]);
        http::json(request, "LichessPuzzleBatch").await
    }

    /// Submits puzzle solutions and updates ratings.
    ///
    /// When `nb` > 0, the response also carries a fresh batch of `nb` puzzles
    /// (equivalent to calling [`batch`](Self::batch)); pass `0` to skip it.
    /// `POST /api/puzzle/batch/{angle}`
    pub async fn solve_batch(
        &self,
        angle: &str,
        solutions: &[LichessPuzzleSolution],
        nb: u32,
    ) -> Result<LichessPuzzleSolveResponse> {
        let path = format!("/api/puzzle/batch/{}", http::segment(angle));
        let body = serde_json::json!({ "solutions": solutions });
        let request = self
            .client
            .request(Method::POST, Host::Default, &path)
            .query(&[("nb", nb)])
            .json(&body);
        http::json(request, "LichessPuzzleSolveResponse").await
    }

    /// Gets the authenticated user's puzzle dashboard for the last `days` days.
    ///
    /// `GET /api/puzzle/dashboard/{days}`
    pub async fn dashboard(&self, days: u32) -> Result<LichessPuzzleDashboard> {
        // `days` is numeric, so it needs no percent-encoding (see `http::segment`).
        let path = format!("/api/puzzle/dashboard/{days}");
        let request = self.client.request(Method::GET, Host::Default, &path);
        http::json(request, "LichessPuzzleDashboard").await
    }

    /// Gets a puzzle replay session for a theme over the last `days` days.
    ///
    /// `GET /api/puzzle/replay/{days}/{theme}`
    pub async fn replay(&self, days: u32, theme: &str) -> Result<LichessPuzzleReplay> {
        let path = format!("/api/puzzle/replay/{days}/{}", http::segment(theme));
        let request = self.client.request(Method::GET, Host::Default, &path);
        http::json(request, "LichessPuzzleReplay").await
    }

    /// Gets a user's Puzzle Storm dashboard.
    ///
    /// `days` sets how many days of history to include. `GET /api/storm/dashboard/{username}`
    pub async fn storm_dashboard(
        &self,
        username: &str,
        days: Option<u32>,
    ) -> Result<LichessStormDashboard> {
        let path = format!("/api/storm/dashboard/{}", http::segment(username));
        let request = self
            .client
            .request(Method::GET, Host::Default, &path)
            .query(&[("days", days)]);
        http::json(request, "LichessStormDashboard").await
    }

    /// Gets the results of a puzzle race. `GET /api/racer/{id}`
    pub async fn racer(&self, id: &str) -> Result<LichessPuzzleRaceResults> {
        let path = format!("/api/racer/{}", http::segment(id));
        let request = self.client.request(Method::GET, Host::Default, &path);
        http::json(request, "LichessPuzzleRaceResults").await
    }

    /// Creates a new puzzle race. `POST /api/racer`
    pub async fn create_racer(&self) -> Result<LichessPuzzleRacer> {
        let request = self
            .client
            .request(Method::POST, Host::Default, "/api/racer");
        http::json(request, "LichessPuzzleRacer").await
    }
}

impl LichessClient {
    /// Puzzles API: the daily puzzle, lookups, and activity.
    #[must_use]
    pub fn puzzles(&self) -> PuzzlesApi<'_> {
        PuzzlesApi::new(self)
    }
}

/// How hard a puzzle should be, relative to the user's rating.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum PuzzleDifficulty {
    /// 600 points below.
    Easiest,
    /// 300 points below.
    Easier,
    /// Around the rating.
    Normal,
    /// 300 points above.
    Harder,
    /// 600 points above.
    Hardest,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_query_omits_unset_fields() {
        let query = ActivityQuery {
            max: Some(10),
            before: None,
            since: Some(5),
        };
        assert_eq!(
            serde_urlencoded::to_string(&query).unwrap(),
            "max=10&since=5"
        );
    }
}
