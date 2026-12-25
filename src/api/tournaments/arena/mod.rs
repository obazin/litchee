//! The Arena Tournaments API: create, run, join, and export arena tournaments.
//!
//! Reached through [`LichessClient::arena`].

use futures_util::stream::BoxStream;
use reqwest::Method;
use serde::Serialize;

use crate::client::LichessClient;
use crate::config::Host;
use crate::error::Result;
use crate::http;
use crate::model::LichessTournamentStatus;

mod details;
mod model;
mod request;

pub use details::{
    LichessArenaDuel, LichessArenaDuelPlayer, LichessArenaFeatured, LichessArenaFeaturedClock,
    LichessArenaFeaturedPlayer, LichessArenaGreatPlayer, LichessArenaPodiumGames,
    LichessArenaPodiumPlayer, LichessArenaQuote, LichessArenaSpotlight, LichessArenaStats,
};
pub use model::{
    LichessArena, LichessArenaClock, LichessArenaFull, LichessArenaList, LichessArenaMinRatedGames,
    LichessArenaPerf, LichessArenaPlayed, LichessArenaPlayedResult, LichessArenaPlayer,
    LichessArenaPosition, LichessArenaRatingLimit, LichessArenaResult, LichessArenaSchedule,
    LichessArenaSheet, LichessArenaStanding, LichessArenaTeamBattle, LichessTeamBattlePlayer,
    LichessTeamBattleStandings, LichessTeamBattleTeam,
};
pub use request::{ArenaConditions, ArenaGamesRequest, CreateArenaRequest};

/// Form body for joining an arena tournament.
#[derive(Debug, Serialize)]
struct JoinArenaForm<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    password: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    team: Option<&'a str>,
    #[serde(rename = "pairMeAsap", skip_serializing_if = "Option::is_none")]
    pair_me_asap: Option<bool>,
}

/// Accessor for the Arena Tournaments API.
#[derive(Debug)]
pub struct ArenaApi<'a> {
    client: &'a LichessClient,
}

impl<'a> ArenaApi<'a> {
    /// Binds the accessor to a client.
    pub(crate) fn new(client: &'a LichessClient) -> Self {
        Self { client }
    }

    /// Lists current arena tournaments. `GET /api/tournament`
    pub async fn list(&self) -> Result<LichessArenaList> {
        let request = self
            .client
            .request(Method::GET, Host::Default, "/api/tournament");
        http::json(request, "LichessArenaList").await
    }

    /// Gets full details of a tournament. `GET /api/tournament/{id}`
    ///
    /// `page` selects a page of the standings (defaults to the first).
    pub async fn get(&self, id: &str, page: Option<u32>) -> Result<LichessArenaFull> {
        let path = format!("/api/tournament/{}", http::segment(id));
        let request = self
            .client
            .request(Method::GET, Host::Default, &path)
            .query(&[("page", page)]);
        http::json(request, "LichessArenaFull").await
    }

    /// Creates an arena tournament. `POST /api/tournament`
    #[must_use]
    pub fn create(
        &self,
        name: &'a str,
        clock_time: f32,
        clock_increment: u32,
        minutes: u32,
    ) -> CreateArenaRequest<'a> {
        CreateArenaRequest::new(
            self.client,
            None,
            name,
            clock_time,
            clock_increment,
            minutes,
        )
    }

    /// Updates an existing arena tournament. `POST /api/tournament/{id}`
    #[must_use]
    pub fn update(
        &self,
        id: &'a str,
        name: &'a str,
        clock_time: f32,
        clock_increment: u32,
        minutes: u32,
    ) -> CreateArenaRequest<'a> {
        CreateArenaRequest::new(
            self.client,
            Some(id),
            name,
            clock_time,
            clock_increment,
            minutes,
        )
    }

    /// Configures a team battle. `POST /api/tournament/team-battle/{id}`
    pub async fn setup_team_battle(
        &self,
        id: &str,
        team_ids: &[&str],
        nb_leaders: u32,
    ) -> Result<LichessArenaFull> {
        let path = format!("/api/tournament/team-battle/{}", http::segment(id));
        let request = self
            .client
            .request(Method::POST, Host::Default, &path)
            .form(&[
                ("teams", team_ids.join(",").as_str()),
                ("nbLeaders", nb_leaders.to_string().as_str()),
            ]);
        http::json(request, "LichessArenaFull").await
    }

    /// Gets the team standings of a team-battle arena.
    /// `GET /api/tournament/{id}/teams`
    pub async fn teams(&self, id: &str) -> Result<LichessTeamBattleStandings> {
        let path = format!("/api/tournament/{}/teams", http::segment(id));
        let request = self.client.request(Method::GET, Host::Default, &path);
        http::json(request, "LichessTeamBattleStandings").await
    }

    /// Streams the arenas created by a user (NDJSON).
    /// `GET /api/user/{username}/tournament/created`
    ///
    /// `nb` limits the count; `status` keeps only the given lifecycle stages
    /// (none means all of them).
    pub async fn created_by(
        &self,
        username: &str,
        nb: Option<u32>,
        status: &[LichessTournamentStatus],
    ) -> Result<BoxStream<'static, Result<LichessArena>>> {
        let path = format!("/api/user/{}/tournament/created", http::segment(username));
        let status: Vec<(&str, u32)> = status
            .iter()
            .map(|stage| ("status", stage.code()))
            .collect();
        let request = self
            .client
            .request(Method::GET, Host::Default, &path)
            .query(&[("nb", nb)])
            .query(&status);
        http::stream(request, self.client.max_line_bytes()).await
    }

    /// Streams the arenas a user has played (NDJSON).
    /// `GET /api/user/{username}/tournament/played`
    ///
    /// `nb` limits the count; `performance` includes performance ratings.
    pub async fn played_by(
        &self,
        username: &str,
        nb: Option<u32>,
        performance: Option<bool>,
    ) -> Result<BoxStream<'static, Result<LichessArenaPlayed>>> {
        let path = format!("/api/user/{}/tournament/played", http::segment(username));
        let request = self
            .client
            .request(Method::GET, Host::Default, &path)
            .query(&[("nb", nb)])
            .query(&[("performance", performance)]);
        http::stream(request, self.client.max_line_bytes()).await
    }

    /// Joins a tournament. `POST /api/tournament/{id}/join`
    ///
    /// `password` is the entry code (or user-specific code); `team` picks the
    /// team for a team battle; `pair_me_asap` requests immediate pairing.
    pub async fn join(
        &self,
        id: &str,
        password: Option<&str>,
        team: Option<&str>,
        pair_me_asap: Option<bool>,
    ) -> Result<()> {
        let path = format!("/api/tournament/{}/join", http::segment(id));
        let form = JoinArenaForm {
            password,
            team,
            pair_me_asap,
        };
        let request = self
            .client
            .request(Method::POST, Host::Default, &path)
            .form(&form);
        http::ok(request).await
    }

    /// Withdraws from a tournament. `POST /api/tournament/{id}/withdraw`
    pub async fn withdraw(&self, id: &str) -> Result<()> {
        let path = format!("/api/tournament/{}/withdraw", http::segment(id));
        http::ok(self.client.request(Method::POST, Host::Default, &path)).await
    }

    /// Terminates a tournament you created. `POST /api/tournament/{id}/terminate`
    pub async fn terminate(&self, id: &str) -> Result<()> {
        let path = format!("/api/tournament/{}/terminate", http::segment(id));
        http::ok(self.client.request(Method::POST, Host::Default, &path)).await
    }

    /// Streams a tournament's results. `GET /api/tournament/{id}/results`
    ///
    /// `nb` limits the count; `sheet` includes each player's score sheet.
    pub async fn results(
        &self,
        id: &str,
        nb: Option<u32>,
        sheet: Option<bool>,
    ) -> Result<BoxStream<'static, Result<LichessArenaResult>>> {
        let path = format!("/api/tournament/{}/results", http::segment(id));
        let request = self
            .client
            .request(Method::GET, Host::Default, &path)
            .query(&[("nb", nb)])
            .query(&[("sheet", sheet)]);
        http::stream(request, self.client.max_line_bytes()).await
    }

    /// Starts an export of a tournament's games. `GET /api/tournament/{id}/games`
    ///
    /// Finish with [`stream`](ArenaGamesRequest::stream) or
    /// [`pgn`](ArenaGamesRequest::pgn).
    #[must_use]
    pub fn games(&self, id: &'a str) -> ArenaGamesRequest<'a> {
        ArenaGamesRequest::new(self.client, id)
    }
}

impl LichessClient {
    /// Arena Tournaments API.
    #[must_use]
    pub fn arena(&self) -> ArenaApi<'_> {
        ArenaApi::new(self)
    }
}
