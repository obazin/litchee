//! DTOs for the Broadcasts API.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::model::{LichessLightUser, LichessTitle};

/// A broadcast tournament's metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcastTour {
    /// The tournament id.
    pub id: String,
    /// The tournament name.
    pub name: String,
    /// The URL slug.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// The description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The canonical URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The promotion tier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<i32>,
    /// Creation time (Unix milliseconds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<i64>,
    /// The cover image URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// The first and last day (Unix milliseconds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dates: Option<Vec<i64>>,
    /// Display information.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info: Option<LichessBroadcastTourInfo>,
    /// Whether to show a team leaderboard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team_table: Option<bool>,
    /// Whether to show team scores.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_team_scores: Option<bool>,
    /// The owner, for a community broadcast.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_owner: Option<LichessLightUser>,
}

/// A round within a broadcast tournament.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcastRoundInfo {
    /// The round id.
    pub id: String,
    /// The round name.
    pub name: String,
    /// The URL slug.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// The canonical URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Creation time (Unix milliseconds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<i64>,
    /// Whether the round is rated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rated: Option<bool>,
    /// Whether the round is currently ongoing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ongoing: Option<bool>,
    /// Start time (Unix milliseconds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<i64>,
    /// Finish time (Unix milliseconds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<i64>,
    /// Whether the round has finished.
    ///
    /// **Deprecated** upstream (Lichess API): rely on
    /// [`finished_at`](Self::finished_at) being set instead of this flag.
    #[deprecated(
        since = "0.1.9",
        note = "deprecated by the Lichess API; use `finished_at` instead"
    )]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished: Option<bool>,
    /// Whether the round starts once the previous one finishes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts_after_previous: Option<bool>,
    /// Scoring overrides, per color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_scoring: Option<LichessBroadcastCustomScoring>,
}

/// A broadcast tournament together with its rounds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcast {
    /// The tournament.
    pub tour: LichessBroadcastTour,
    /// The group this tournament belongs to, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// The rounds.
    #[serde(default)]
    pub rounds: Vec<LichessBroadcastRoundInfo>,
    /// The id of the round shown by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_round_id: Option<String>,
    /// Photos of players, keyed by FIDE id, when available.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub photos: HashMap<String, LichessBroadcastPhoto>,
}

/// A broadcast tournament with its rounds and its whole group.
/// `GET /api/broadcast/{broadcastTournamentId}`
///
/// Unlike [`LichessBroadcast`], whose `group` is only the group's name, this
/// endpoint returns the group itself: its id, name, and sibling tournaments
/// (spec schema `BroadcastWithRoundsAndFullGroup`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcastWithFullGroup {
    /// The tournament.
    pub tour: LichessBroadcastTour,
    /// The group this tournament belongs to, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<LichessBroadcastGroup>,
    /// The rounds.
    pub rounds: Vec<LichessBroadcastRoundInfo>,
    /// The id of the round shown by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_round_id: Option<String>,
    /// Photos of players, keyed by FIDE id, when available.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub photos: HashMap<String, LichessBroadcastPhoto>,
}

/// A group of broadcast tournaments (e.g. the open and women sections of one
/// event). Spec schema `BroadcastGroup`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastGroup {
    /// The group id.
    pub id: String,
    /// The URL slug.
    pub slug: String,
    /// The group name.
    pub name: String,
    /// The tournaments of the group.
    pub tours: Vec<LichessBroadcastGroupTour>,
}

/// A tournament listed in a [`LichessBroadcastGroup`]. Spec schema
/// `BroadcastGroupTour`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastGroupTour {
    /// The tournament id.
    pub id: String,
    /// The tournament name within the group.
    pub name: String,
    /// Whether the tournament is the one currently featured in the group.
    pub active: bool,
    /// Whether the tournament is live.
    pub live: bool,
}

/// A player photo. Spec schema `BroadcastPhotos` (one entry).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastPhoto {
    /// URL of a small (100x100) thumbnail.
    pub small: String,
    /// URL of a medium (500x500) version.
    pub medium: String,
    /// The credit to show next to the photo, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<String>,
}

/// A broadcast tournament with its current round, as listed in pages.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastPreview {
    /// The tournament.
    pub tour: LichessBroadcastTour,
    /// The name of the group the tournament belongs to, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// The current or latest round.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round: Option<LichessBroadcastRoundInfo>,
}

/// A page of broadcast tournaments.
/// `GET /api/broadcast/search`, `GET /api/broadcast/by/{username}`
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcastPage {
    /// The current page number.
    pub current_page: u32,
    /// Maximum results per page.
    pub max_per_page: u32,
    /// The broadcasts on this page.
    #[serde(default)]
    pub current_page_results: Vec<LichessBroadcastPreview>,
    /// The previous page number, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_page: Option<u32>,
    /// The next page number, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_page: Option<u32>,
    /// The number of results on all pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nb_results: Option<u32>,
    /// The number of pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nb_pages: Option<u32>,
}

/// The top broadcasts. `GET /api/broadcast/top`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastTop {
    /// Currently-active broadcasts.
    #[serde(default)]
    pub active: Vec<LichessBroadcastPreview>,
    /// Upcoming broadcasts. **Deprecated** upstream: always empty.
    #[serde(default)]
    pub upcoming: Vec<LichessBroadcastPreview>,
    /// A page of past broadcasts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub past: Option<LichessBroadcastPage>,
}

/// Display information about a broadcast tournament.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastTourInfo {
    /// The format, e.g. `8-player round-robin`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// The time control, in words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tc: Option<String>,
    /// The FIDE rating category.
    #[serde(rename = "fideTC", default, skip_serializing_if = "Option::is_none")]
    pub fide_tc: Option<LichessFideTimeControl>,
    /// The time zone, e.g. `America/New_York`.
    #[serde(rename = "timeZone", default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// The location.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// The best participating players.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub players: Option<String>,
    /// The official website.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    /// The official standings page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standings: Option<String>,
    /// The tournament regulations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regulations: Option<String>,
}

/// A FIDE rating category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum LichessFideTimeControl {
    /// Standard.
    Standard,
    /// Rapid.
    Rapid,
    /// Blitz.
    Blitz,
}

/// Points awarded for a win and a draw.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastPoints {
    /// Points for a win.
    pub win: f64,
    /// Points for a draw.
    pub draw: f64,
}

/// Scoring overrides for both colors of a round.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastCustomScoring {
    /// Points awarded to White.
    pub white: LichessBroadcastPoints,
    /// Points awarded to Black.
    pub black: LichessBroadcastPoints,
}

/// A round with its games.
/// `GET /api/broadcast/{tourSlug}/{roundSlug}/{roundId}`
///
/// Creating a round returns no games.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcastRoundView {
    /// The round.
    pub round: LichessBroadcastRoundInfo,
    /// The parent tournament.
    pub tour: LichessBroadcastTour,
    /// What the authenticated user may do in the backing study.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub study: Option<LichessBroadcastStudy>,
    /// The games in the round.
    #[serde(default)]
    pub games: Vec<LichessBroadcastGame>,
    /// The group the tournament belongs to, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<LichessBroadcastGroup>,
    /// Whether the authenticated user is subscribed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_subscribed: Option<bool>,
    /// Photos of players, keyed by FIDE id, when available.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub photos: HashMap<String, LichessBroadcastPhoto>,
}

/// What the authenticated user may do in the study behind a round.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastStudy {
    /// Whether the user may update the study.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub writeable: Option<bool>,
    /// The enabled features.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub features: Option<LichessBroadcastStudyFeatures>,
}

/// The features of the study behind a round enabled for the user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastStudyFeatures {
    /// Whether chat is enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat: Option<bool>,
    /// Whether engine analysis is enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub computer: Option<bool>,
    /// Whether the opening explorer and tablebase are enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explorer: Option<bool>,
}

/// A game in a broadcast round.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcastGame {
    /// The game id.
    pub id: String,
    /// The game name, usually both players.
    pub name: String,
    /// The current position (FEN).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fen: Option<String>,
    /// The white player, then the black player.
    #[serde(default)]
    pub players: Vec<LichessBroadcastGamePlayer>,
    /// The last move in UCI.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_move: Option<String>,
    /// Whether the side to move is in check or checkmated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check: Option<LichessBroadcastCheck>,
    /// Seconds since the last move.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub think_time: Option<u32>,
    /// The result (`*`, `1-0`, `0-1`, or `½-½`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// A player of a game in a broadcast round.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcastGamePlayer {
    /// The player's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The player's title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<LichessTitle>,
    /// The player's rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u32>,
    /// The player's FIDE id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fide_id: Option<u32>,
    /// The player's federation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fed: Option<String>,
    /// Remaining time, in centiseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock: Option<i64>,
}

/// One of the authenticated user's broadcast rounds.
/// `GET /api/broadcast/my-rounds`
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastMyRound {
    /// The round.
    pub round: LichessBroadcastRoundInfo,
    /// The tournament.
    pub tour: LichessBroadcastTour,
    /// What the user may do in the backing study.
    pub study: LichessBroadcastStudy,
}

/// The result of pushing PGN to a round.
/// `POST /api/broadcast/round/{roundId}/push`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastPushResult {
    /// The games found in the PGN.
    pub games: Vec<LichessBroadcastPushedGame>,
}

/// A game found in PGN pushed to a round.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastPushedGame {
    /// The PGN tags.
    pub tags: HashMap<String, String>,
    /// The number of moves, when the game was imported.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moves: Option<u32>,
    /// Why the game was rejected, if it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Whether the side to move is in check or checkmated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum LichessBroadcastCheck {
    /// In check.
    #[serde(rename = "+")]
    Check,
    /// Checkmated.
    #[serde(rename = "#")]
    Checkmate,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(deprecated)] // exercises the deprecated `finished` field on purpose
    fn parses_broadcast_with_rounds() {
        let json = r#"{"tour":{"id":"abc","name":"World Champ","slug":"wc"},
            "rounds":[{"id":"r1","name":"Round 1","slug":"round-1","url":"u",
                       "createdAt":1514505150384,"rated":true,"finished":false}]}"#;
        let broadcast: LichessBroadcast = serde_json::from_str(json).unwrap();
        assert_eq!(broadcast.tour.name, "World Champ");
        assert_eq!(broadcast.rounds[0].id, "r1");
        assert_eq!(broadcast.rounds[0].created_at, Some(1_514_505_150_384));
        assert_eq!(broadcast.rounds[0].finished, Some(false));
    }

    #[test]
    #[allow(deprecated)] // asserts the deprecated `finished` field defaults to None
    fn parses_round_without_rated_or_finished() {
        // Per the spec, `rated` is no longer required and `finished` is
        // deprecated; a round omitting both must still deserialize.
        let json = r#"{"tour":{"id":"abc","name":"Champ","slug":"c"},
            "rounds":[{"id":"r1","name":"Round 1","slug":"round-1","url":"u"}]}"#;
        let broadcast: LichessBroadcast = serde_json::from_str(json).unwrap();
        assert_eq!(broadcast.rounds[0].rated, None);
        assert_eq!(broadcast.rounds[0].finished, None);
    }

    #[test]
    fn parses_tournament_with_full_group_and_photos() {
        // `GET /api/broadcast/{id}` sends the whole group as an object, not
        // the group's name as `LichessBroadcast` expects.
        let json = r#"{"tour":{"id":"abc","name":"Women"},"rounds":[],
            "group":{"id":"g1","slug":"olympiad","name":"Olympiad",
                     "tours":[{"id":"abc","name":"Women","active":true,"live":false}]},
            "photos":{"623725":{"small":"s.webp","medium":"m.webp","credit":"FIDE"}}}"#;
        let broadcast: LichessBroadcastWithFullGroup = serde_json::from_str(json).unwrap();
        let group = broadcast.group.expect("the group is decoded");
        assert_eq!((group.id.as_str(), group.name.as_str()), ("g1", "Olympiad"));
        assert!(group.tours[0].active && !group.tours[0].live);
        assert_eq!(broadcast.photos["623725"].credit.as_deref(), Some("FIDE"));
    }

    #[test]
    fn parses_tournament_without_group() {
        let json = r#"{"tour":{"id":"abc","name":"Solo"},"rounds":[],"photos":{}}"#;
        let broadcast: LichessBroadcastWithFullGroup = serde_json::from_str(json).unwrap();
        assert!(broadcast.group.is_none() && broadcast.photos.is_empty());
    }
}
