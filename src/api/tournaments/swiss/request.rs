//! Request builders for the Swiss Tournaments API.

use futures_util::stream::BoxStream;
use reqwest::Method;
use serde::Serialize;

use super::{LichessSwiss, map_unauthorized_edit};
use crate::api::gameplay::games::LichessGame;
use crate::client::LichessClient;
use crate::config::Host;
use crate::error::Result;
use crate::http;
use crate::model::{GameExportOptions, LichessVariantKey};

/// The interval between Swiss rounds.
///
/// Serializes to the wire integer the spec expects, including the two sentinel
/// values that a plain seconds count cannot express.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(into = "i32")]
#[non_exhaustive]
pub enum SwissRoundInterval {
    /// Let Lichess pick a sensible value automatically (wire `-1`).
    Auto,
    /// Schedule each round manually from the tournament UI (wire `99999999`).
    Manual,
    /// A fixed number of seconds between rounds.
    Seconds(u32),
}

impl From<SwissRoundInterval> for i32 {
    fn from(interval: SwissRoundInterval) -> Self {
        match interval {
            SwissRoundInterval::Auto => -1,
            SwissRoundInterval::Manual => 99_999_999,
            SwissRoundInterval::Seconds(seconds) => i32::try_from(seconds).unwrap_or(i32::MAX),
        }
    }
}

/// Form body for creating a swiss tournament (flat, non-`conditions` fields).
#[derive(Debug, Default, Serialize)]
struct CreateForm<'a> {
    #[serde(rename = "clock.limit")]
    clock_limit: u32,
    #[serde(rename = "clock.increment")]
    clock_increment: u32,
    #[serde(rename = "nbRounds")]
    nb_rounds: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rated: Option<bool>,
    #[serde(rename = "roundInterval", skip_serializing_if = "Option::is_none")]
    round_interval: Option<SwissRoundInterval>,
    #[serde(rename = "startsAt", skip_serializing_if = "Option::is_none")]
    starts_at: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    variant: Option<LichessVariantKey>,
    #[serde(skip_serializing_if = "Option::is_none")]
    position: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    password: Option<&'a str>,
    #[serde(rename = "forbiddenPairings", skip_serializing_if = "Option::is_none")]
    forbidden_pairings: Option<&'a str>,
    #[serde(rename = "manualPairings", skip_serializing_if = "Option::is_none")]
    manual_pairings: Option<&'a str>,
    #[serde(rename = "chatFor", skip_serializing_if = "Option::is_none")]
    chat_for: Option<u32>,
}

/// Entry conditions for a swiss tournament, serialized as `conditions.*` keys.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SwissConditions<'a> {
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
        rename = "conditions.playYourGames",
        skip_serializing_if = "Option::is_none"
    )]
    play_your_games: Option<bool>,
}

impl<'a> SwissConditions<'a> {
    /// Minimum rating to join.
    #[must_use]
    pub fn min_rating(mut self, rating: u32) -> Self {
        self.min_rating = Some(rating);
        self
    }

    /// Maximum rating to join.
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

    /// Require players to have played their games (no repeated no-shows).
    #[must_use]
    pub fn play_your_games(mut self, value: bool) -> Self {
        self.play_your_games = Some(value);
        self
    }
}

/// Builder for creating or editing a swiss tournament.
#[derive(Debug)]
pub struct CreateSwissRequest<'a> {
    client: &'a LichessClient,
    /// Team id for creation, or tournament id when editing.
    target_id: &'a str,
    edit: bool,
    form: CreateForm<'a>,
    conditions: SwissConditions<'a>,
}

impl<'a> CreateSwissRequest<'a> {
    /// Creates the request builder.
    pub(super) fn new(
        client: &'a LichessClient,
        target_id: &'a str,
        edit: bool,
        clock_limit: u32,
        clock_increment: u32,
        nb_rounds: u32,
    ) -> Self {
        Self {
            client,
            target_id,
            edit,
            form: CreateForm {
                clock_limit,
                clock_increment,
                nb_rounds,
                ..Default::default()
            },
            conditions: SwissConditions::default(),
        }
    }

    /// Sets the tournament name.
    #[must_use]
    pub fn name(mut self, name: &'a str) -> Self {
        self.form.name = Some(name);
        self
    }

    /// Sets whether the tournament is rated.
    #[must_use]
    pub fn rated(mut self, rated: bool) -> Self {
        self.form.rated = Some(rated);
        self
    }

    /// Sets the interval between rounds.
    ///
    /// Use [`SwissRoundInterval::Seconds`] for a fixed gap, or `Auto`/`Manual`
    /// for the spec's sentinel values.
    #[must_use]
    pub fn round_interval(mut self, interval: SwissRoundInterval) -> Self {
        self.form.round_interval = Some(interval);
        self
    }

    /// Starts the tournament at this timestamp (Unix milliseconds).
    #[must_use]
    pub fn starts_at(mut self, timestamp: i64) -> Self {
        self.form.starts_at = Some(timestamp);
        self
    }

    /// Sets the variant.
    #[must_use]
    pub fn variant(mut self, variant: LichessVariantKey) -> Self {
        self.form.variant = Some(variant);
        self
    }

    /// Sets a custom starting position (FEN).
    #[must_use]
    pub fn position(mut self, fen: &'a str) -> Self {
        self.form.position = Some(fen);
        self
    }

    /// Sets the tournament description.
    #[must_use]
    pub fn description(mut self, description: &'a str) -> Self {
        self.form.description = Some(description);
        self
    }

    /// Makes the tournament private, restricted by this password.
    #[must_use]
    pub fn password(mut self, password: &'a str) -> Self {
        self.form.password = Some(password);
        self
    }

    /// Sets pairings that must not occur (newline-separated username pairs).
    #[must_use]
    pub fn forbidden_pairings(mut self, pairings: &'a str) -> Self {
        self.form.forbidden_pairings = Some(pairings);
        self
    }

    /// Sets manual pairings for the next round (newline-separated username pairs).
    #[must_use]
    pub fn manual_pairings(mut self, pairings: &'a str) -> Self {
        self.form.manual_pairings = Some(pairings);
        self
    }

    /// Sets who may use the chat.
    #[must_use]
    pub fn chat_for(mut self, access: SwissChatAccess) -> Self {
        self.form.chat_for = Some(access.code());
        self
    }

    /// Sets the entry conditions.
    #[must_use]
    pub fn conditions(mut self, conditions: SwissConditions<'a>) -> Self {
        self.conditions = conditions;
        self
    }

    /// Creates or updates the tournament.
    pub async fn send(self) -> Result<LichessSwiss> {
        let path = self.path();
        let request = self
            .client
            .request(Method::POST, Host::Default, &path)
            .form_parts(&self.form, &self.conditions);
        let result = http::json(request, "LichessSwiss").await;
        if self.edit {
            result.map_err(map_unauthorized_edit)
        } else {
            result
        }
    }

    /// The create or edit path for this request.
    fn path(&self) -> String {
        if self.edit {
            format!("/api/swiss/{}/edit", http::segment(self.target_id))
        } else {
            format!("/api/swiss/new/{}", http::segment(self.target_id))
        }
    }
}

/// Builder for exporting a swiss tournament's games
/// (`GET /api/swiss/{id}/games`).
#[derive(Debug)]
pub struct SwissGamesRequest<'a> {
    client: &'a LichessClient,
    id: &'a str,
    player: Option<&'a str>,
    export: GameExportOptions,
}

impl<'a> SwissGamesRequest<'a> {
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
        let path = format!("/api/swiss/{}/games", http::segment(self.id));
        self.client
            .request(Method::GET, Host::Default, &path)
            .header(reqwest::header::ACCEPT, accept)
            .query(&[("player", self.player)])
            .query(&self.export)
    }
}

/// Who may read and write in the chat of a swiss tournament.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SwissChatAccess {
    /// Nobody.
    Nobody,
    /// Team leaders.
    TeamLeaders,
    /// Team members.
    TeamMembers,
    /// Everyone.
    Everyone,
}

impl SwissChatAccess {
    /// The numeric code Lichess uses.
    fn code(self) -> u32 {
        match self {
            Self::Nobody => 0,
            Self::TeamLeaders => 10,
            Self::TeamMembers => 20,
            Self::Everyone => 30,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conditions_serialize_to_dotted_keys() {
        let query = serde_urlencoded::to_string(
            SwissConditions::default()
                .max_rating(2200)
                .play_your_games(true),
        )
        .unwrap();
        assert!(query.contains("conditions.maxRating.rating=2200"));
        assert!(query.contains("conditions.playYourGames=true"));
    }

    #[test]
    fn empty_conditions_serialize_to_nothing() {
        assert_eq!(
            serde_urlencoded::to_string(SwissConditions::default()).unwrap(),
            ""
        );
    }

    #[test]
    fn round_interval_serializes_sentinels_and_seconds() {
        let cases = [
            (SwissRoundInterval::Auto, "roundInterval=-1"),
            (SwissRoundInterval::Manual, "roundInterval=99999999"),
            (SwissRoundInterval::Seconds(60), "roundInterval=60"),
        ];
        for (interval, expected) in cases {
            let form = serde_urlencoded::to_string([("roundInterval", interval)]).unwrap();
            assert_eq!(form, expected);
        }
    }

    #[test]
    fn chat_access_codes_match_the_spec() {
        let codes = [
            SwissChatAccess::Nobody,
            SwissChatAccess::TeamLeaders,
            SwissChatAccess::TeamMembers,
            SwissChatAccess::Everyone,
        ]
        .map(SwissChatAccess::code);
        assert_eq!(codes, [0, 10, 20, 30]);
    }
}
