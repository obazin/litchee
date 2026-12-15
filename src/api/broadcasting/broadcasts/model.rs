//! DTOs for the Broadcasts API.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A broadcast tournament's metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
}

/// A round within a broadcast tournament.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
    #[deprecated(note = "deprecated by the Lichess API; use `finished_at` instead")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished: Option<bool>,
}

/// A broadcast tournament together with its rounds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
}

/// A broadcast tournament with its rounds and its whole group.
/// `GET /api/broadcast/{broadcastTournamentId}`
///
/// Unlike [`LichessBroadcast`], whose `group` is only the group's name, this
/// endpoint returns the group itself: its id, name, and sibling tournaments
/// (spec schema `BroadcastWithRoundsAndFullGroup`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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

/// The top broadcasts. `GET /api/broadcast/top`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastTop {
    /// Currently-active broadcasts.
    #[serde(default)]
    pub active: Vec<LichessBroadcast>,
    /// Upcoming broadcasts.
    #[serde(default)]
    pub upcoming: Vec<LichessBroadcast>,
    /// A page of past broadcasts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub past: Option<Value>,
}

/// A paginated page of broadcast search results.
/// `GET /api/broadcast/search`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcastSearchPage {
    /// The current page number.
    pub current_page: u32,
    /// Maximum results per page.
    pub max_per_page: u32,
    /// The broadcasts on this page.
    #[serde(default)]
    pub current_page_results: Vec<LichessBroadcast>,
    /// The previous page number, if any.
    #[serde(default)]
    pub previous_page: Option<u32>,
    /// The next page number, if any.
    #[serde(default)]
    pub next_page: Option<u32>,
}

/// A round with its games. `GET /api/broadcast/{tourSlug}/{roundSlug}/{roundId}`
///
/// The deeply-nested round/study/games payloads are preserved verbatim.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastRoundView {
    /// The parent tournament.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tour: Option<LichessBroadcastTour>,
    /// The round info.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round: Option<Value>,
    /// The games in the round.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub games: Option<Value>,
    /// The backing study info.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub study: Option<Value>,
}

/// A player entry in a broadcast. `GET /broadcast/{id}/players`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastPlayerEntry {
    /// The player's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// All other fields, preserved verbatim.
    #[serde(flatten)]
    pub other: HashMap<String, Value>,
}

/// One of the authenticated user's broadcast rounds.
/// `GET /api/broadcast/my-rounds`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastMyRound {
    /// All fields, preserved verbatim (round + tour + study).
    #[serde(flatten)]
    pub data: HashMap<String, Value>,
}

/// The result of pushing PGN to a round.
/// `POST /api/broadcast/round/{roundId}/push`
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastPushResult {
    /// All fields, preserved verbatim.
    #[serde(flatten)]
    pub data: HashMap<String, Value>,
}
