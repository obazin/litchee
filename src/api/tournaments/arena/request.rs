//! Request builders for the Arena Tournaments API.

use futures_util::stream::BoxStream;
use reqwest::Method;
use serde::Serialize;

use super::LichessArenaFull;
use crate::api::gameplay::games::LichessGame;
use crate::client::LichessClient;
use crate::config::Host;
use crate::error::Result;
use crate::http;
use crate::model::{GameExportOptions, LichessVariantKey};

/// Form body for creating an arena tournament (flat, non-`conditions` fields).
#[derive(Debug, Default, Serialize)]
struct CreateForm<'a> {
    name: &'a str,
    #[serde(rename = "clockTime")]
    clock_time: f32,
    #[serde(rename = "clockIncrement")]
    clock_increment: u32,
    minutes: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    rated: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    variant: Option<LichessVariantKey>,
    #[serde(rename = "waitMinutes", skip_serializing_if = "Option::is_none")]
    wait_minutes: Option<u32>,
    #[serde(rename = "startDate", skip_serializing_if = "Option::is_none")]
    start_date: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    position: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    berserkable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    streakable: Option<bool>,
    #[serde(rename = "hasChat", skip_serializing_if = "Option::is_none")]
    has_chat: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    password: Option<&'a str>,
    #[serde(rename = "teamBattleByTeam", skip_serializing_if = "Option::is_none")]
    team_battle_by_team: Option<&'a str>,
}

/// Entry conditions for an arena tournament, serialized as `conditions.*` keys.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ArenaConditions<'a> {
    #[serde(
        rename = "conditions.minRating.rating",
        skip_serializing_if = "Option::is_none"
    )]
    min_rating: Option<u32>,
    #[serde(
        rename = "conditions.maxRating.rating",
        skip_serializing_if = "Option::is_none"
    )]
    max_rating: Option<u32>,
    #[serde(
        rename = "conditions.nbRatedGame.nb",
        skip_serializing_if = "Option::is_none"
    )]
    nb_rated_games: Option<u32>,
    #[serde(
        rename = "conditions.allowList",
        skip_serializing_if = "Option::is_none"
    )]
    allow_list: Option<&'a str>,
    #[serde(
        rename = "conditions.teamMember.teamId",
        skip_serializing_if = "Option::is_none"
    )]
    team_member: Option<&'a str>,
    #[serde(rename = "conditions.bots", skip_serializing_if = "Option::is_none")]
    bots: Option<bool>,
    #[serde(
        rename = "conditions.accountAge",
        skip_serializing_if = "Option::is_none"
    )]
    account_age: Option<u32>,
}

impl<'a> ArenaConditions<'a> {
    /// Minimum rating to join.
    #[must_use]
    pub fn min_rating(mut self, rating: u32) -> Self {
        self.min_rating = Some(rating);
        self
    }

    /// Maximum rating to join (best rating over the last 7 days).
    #[must_use]
    pub fn max_rating(mut self, rating: u32) -> Self {
        self.max_rating = Some(rating);
        self
    }

    /// Minimum number of rated games required to join.
    #[must_use]
    pub fn nb_rated_games(mut self, count: u32) -> Self {
        self.nb_rated_games = Some(count);
        self
    }

    /// Comma-separated usernames allowed to join (append `%titled` to also allow
    /// any titled player).
    #[must_use]
    pub fn allow_list(mut self, usernames: &'a str) -> Self {
        self.allow_list = Some(usernames);
        self
    }

    /// Restrict entry to members of this team.
    #[must_use]
    pub fn team_member(mut self, team_id: &'a str) -> Self {
        self.team_member = Some(team_id);
        self
    }

    /// Whether bots may join.
    #[must_use]
    pub fn bots(mut self, allowed: bool) -> Self {
        self.bots = Some(allowed);
        self
    }

    /// Minimum account age in days required to join.
    #[must_use]
    pub fn account_age(mut self, days: u32) -> Self {
        self.account_age = Some(days);
        self
    }
}

/// Builder for exporting an arena tournament's games
/// (`GET /api/tournament/{id}/games`).
#[derive(Debug)]
pub struct ArenaGamesRequest<'a> {
    client: &'a LichessClient,
    id: &'a str,
    player: Option<&'a str>,
    export: GameExportOptions,
}

impl<'a> ArenaGamesRequest<'a> {
    /// Creates the request builder.
    pub(crate) fn new(client: &'a LichessClient, id: &'a str) -> Self {
        Self {
            client,
            id,
            player: None,
            export: GameExportOptions::default(),
        }
    }

    /// Only games featuring this player.
    #[must_use]
    pub fn player(mut self, player: &'a str) -> Self {
        self.player = Some(player);
        self
    }

    /// Sets the shared export-format options (moves, clocks, evals, …).
    #[must_use]
    pub fn export(mut self, options: GameExportOptions) -> Self {
        self.export = options;
        self
    }

    /// Executes the export, streaming the decoded games.
    pub async fn stream(self) -> Result<BoxStream<'static, Result<LichessGame>>> {
        let request = self.request(http::ACCEPT_NDJSON);
        http::stream(request, self.client.max_line_bytes()).await
    }

    /// Executes the export, returning all games as one PGN string.
    pub async fn pgn(self) -> Result<String> {
        http::text(self.request(http::ACCEPT_PGN)).await
    }

    /// Builds the request with the given `Accept` representation.
    fn request(&self, accept: &'static str) -> http::ApiRequest {
        let path = format!("/api/tournament/{}/games", http::segment(self.id));
        self.client
            .request(Method::GET, Host::Default, &path)
            .header(reqwest::header::ACCEPT, accept)
            .query(&[("player", self.player)])
            .query(&self.export)
    }
}

/// Builder for creating or updating an arena tournament.
#[derive(Debug)]
pub struct CreateArenaRequest<'a> {
    client: &'a LichessClient,
    id: Option<&'a str>,
    form: CreateForm<'a>,
    conditions: ArenaConditions<'a>,
}

impl<'a> CreateArenaRequest<'a> {
    /// Creates the request builder.
    pub(super) fn new(
        client: &'a LichessClient,
        id: Option<&'a str>,
        name: &'a str,
        clock_time: f32,
        clock_increment: u32,
        minutes: u32,
    ) -> Self {
        Self {
            client,
            id,
            form: CreateForm {
                name,
                clock_time,
                clock_increment,
                minutes,
                ..Default::default()
            },
            conditions: ArenaConditions::default(),
        }
    }

    /// Sets whether the tournament is rated.
    #[must_use]
    pub fn rated(mut self, rated: bool) -> Self {
        self.form.rated = Some(rated);
        self
    }

    /// Sets the variant.
    #[must_use]
    pub fn variant(mut self, variant: LichessVariantKey) -> Self {
        self.form.variant = Some(variant);
        self
    }

    /// Sets how many minutes to wait before starting.
    #[must_use]
    pub fn wait_minutes(mut self, minutes: u32) -> Self {
        self.form.wait_minutes = Some(minutes);
        self
    }

    /// Starts the tournament at this timestamp (ms), overriding `wait_minutes`.
    #[must_use]
    pub fn start_date(mut self, timestamp: i64) -> Self {
        self.form.start_date = Some(timestamp);
        self
    }

    /// Sets a custom starting position (FEN).
    #[must_use]
    pub fn position(mut self, fen: &'a str) -> Self {
        self.form.position = Some(fen);
        self
    }

    /// Sets whether players may berserk.
    #[must_use]
    pub fn berserkable(mut self, value: bool) -> Self {
        self.form.berserkable = Some(value);
        self
    }

    /// Sets whether win streaks grant bonus points.
    #[must_use]
    pub fn streakable(mut self, value: bool) -> Self {
        self.form.streakable = Some(value);
        self
    }

    /// Sets whether players can use the chat.
    #[must_use]
    pub fn has_chat(mut self, value: bool) -> Self {
        self.form.has_chat = Some(value);
        self
    }

    /// Sets the tournament description.
    #[must_use]
    pub fn description(mut self, description: &'a str) -> Self {
        self.form.description = Some(description);
        self
    }

    /// Makes the tournament private, restricted by this password / entry code.
    #[must_use]
    pub fn password(mut self, password: &'a str) -> Self {
        self.form.password = Some(password);
        self
    }

    /// Creates a team battle led by this team (creation only).
    #[must_use]
    pub fn team_battle_by_team(mut self, team_id: &'a str) -> Self {
        self.form.team_battle_by_team = Some(team_id);
        self
    }

    /// Sets the entry conditions.
    #[must_use]
    pub fn conditions(mut self, conditions: ArenaConditions<'a>) -> Self {
        self.conditions = conditions;
        self
    }

    /// Creates or updates the tournament.
    pub async fn send(self) -> Result<LichessArenaFull> {
        let path = match self.id {
            Some(id) => format!("/api/tournament/{}", http::segment(id)),
            None => "/api/tournament".to_owned(),
        };
        let request = self
            .client
            .request(Method::POST, Host::Default, &path)
            .form_parts(&self.form, &self.conditions);
        http::json(request, "LichessArenaFull").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conditions_serialize_to_dotted_keys() {
        let query = serde_urlencoded::to_string(
            ArenaConditions::default()
                .min_rating(1600)
                .allow_list("a,b,%titled")
                .bots(false),
        )
        .unwrap();
        assert!(query.contains("conditions.minRating.rating=1600"));
        assert!(query.contains("conditions.allowList=a%2Cb%2C%25titled"));
        assert!(query.contains("conditions.bots=false"));
    }

    #[test]
    fn empty_conditions_serialize_to_nothing() {
        assert_eq!(
            serde_urlencoded::to_string(ArenaConditions::default()).unwrap(),
            ""
        );
    }
}
