//! DTOs for a user's daily activity feed (`GET /api/user/{username}/activity`).
//!
//! Categories the spec does not document are preserved verbatim in
//! [`LichessActivity::other`].

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::model::{LichessColor, LichessPuzzleModePerf, LichessVariantKey};

/// The time range of a [`LichessActivity`] entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessActivityInterval {
    /// Start time (Unix milliseconds).
    pub start: i64,
    /// End time (Unix milliseconds).
    pub end: i64,
}

/// The rating change over an activity score.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessActivityScoreProgress {
    /// Rating before the day's games.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<i32>,
    /// Rating after the day's games.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<i32>,
}

/// Win/loss/draw counts and rating progress for one category.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessActivityScore {
    /// Games won.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub win: Option<u32>,
    /// Games lost.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loss: Option<u32>,
    /// Games drawn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draw: Option<u32>,
    /// The rating change over the day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rp: Option<LichessActivityScoreProgress>,
}

/// The puzzle activity for a day.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessActivityPuzzles {
    /// The puzzle score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<LichessActivityScore>,
}

/// A tournament reference in an activity entry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessActivityTournament {
    /// The tournament id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The tournament name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// One tournament result within a day's activity.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessActivityTournamentResult {
    /// The tournament.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tournament: Option<LichessActivityTournament>,
    /// Number of games played.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nb_games: Option<u32>,
    /// The user's score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<u32>,
    /// The user's final rank.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rank: Option<u32>,
    /// The rank as a percentile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rank_percent: Option<u32>,
}

/// The tournaments played in a day.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessActivityTournaments {
    /// Number of tournaments entered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nb: Option<u32>,
    /// The best tournament results.
    #[serde(default)]
    pub best: Vec<LichessActivityTournamentResult>,
}

/// One day of a user's activity. `GET /api/user/{username}/activity`
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessActivity {
    /// The time range this entry covers.
    pub interval: LichessActivityInterval,
    /// Games played, keyed by perf (e.g. `blitz`, `bullet`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub games: Option<HashMap<String, LichessActivityScore>>,
    /// Puzzle activity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub puzzles: Option<LichessActivityPuzzles>,
    /// Tournament activity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tournaments: Option<LichessActivityTournaments>,
    /// Puzzle Storm activity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storm: Option<LichessPuzzleModePerf>,
    /// Puzzle Racer activity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub racer: Option<LichessPuzzleModePerf>,
    /// Puzzle Streak activity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub streak: Option<LichessPuzzleModePerf>,
    /// Practice studies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub practice: Option<Vec<LichessActivityPractice>>,
    /// The ids of the simuls played.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub simuls: Option<Vec<String>>,
    /// Moves played in correspondence games.
    #[serde(
        rename = "correspondenceMoves",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub correspondence_moves: Option<LichessActivityCorrespondenceMoves>,
    /// Correspondence games finished.
    #[serde(
        rename = "correspondenceEnds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub correspondence_ends: Option<LichessActivityCorrespondenceEnds>,
    /// Players followed and new followers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follows: Option<LichessActivityFollows>,
    /// Studies created.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub studies: Option<Vec<LichessActivityStudy>>,
    /// Teams joined.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub teams: Option<Vec<LichessActivityTeam>>,
    /// Forum posts, by topic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub posts: Option<Vec<LichessActivityTopic>>,
    /// Patronage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patron: Option<LichessActivityPatron>,
    /// Whether the user streamed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
    /// Any undocumented categories, preserved verbatim.
    #[serde(flatten)]
    pub other: HashMap<String, Value>,
}

/// A practice study worked on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessActivityPractice {
    /// The study URL.
    pub url: String,
    /// The study name.
    pub name: String,
    /// Positions practised.
    pub nb_positions: u32,
}

/// The opponent in a correspondence game: a user, or the AI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessActivityOpponent {
    /// The opponent's id (absent for the AI).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    /// The opponent's rating (absent for the AI).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u32>,
    /// The AI level, for computer opponents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai_level: Option<u32>,
}

/// A correspondence game in the activity feed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessActivityCorrespondenceGame {
    /// The game id.
    pub id: String,
    /// The user's color.
    pub color: LichessColor,
    /// The game URL.
    pub url: String,
    /// The variant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<LichessVariantKey>,
    /// The speed (always `correspondence`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<String>,
    /// The perf key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perf: Option<String>,
    /// Whether the game is rated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rated: Option<bool>,
    /// The opponent.
    pub opponent: LichessActivityOpponent,
}

/// Moves played in correspondence games.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessActivityCorrespondenceMoves {
    /// The number of moves.
    pub nb: u32,
    /// The games.
    pub games: Vec<LichessActivityCorrespondenceGame>,
}

/// Results of finished correspondence games.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessActivityCorrespondenceResults {
    /// The score.
    pub score: LichessActivityScore,
    /// The games.
    pub games: Vec<LichessActivityCorrespondenceGame>,
}

/// Correspondence games finished.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessActivityCorrespondenceEnds {
    /// The results.
    pub correspondence: LichessActivityCorrespondenceResults,
}

/// A list of followed or following players.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessActivityFollowList {
    /// The user ids (possibly truncated).
    pub ids: Vec<String>,
    /// The total number, when the ids are truncated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nb: Option<u32>,
}

/// Players followed and new followers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessActivityFollows {
    /// New followers.
    #[serde(rename = "in", default, skip_serializing_if = "Option::is_none")]
    pub followers: Option<LichessActivityFollowList>,
    /// Players the user started following.
    #[serde(rename = "out", default, skip_serializing_if = "Option::is_none")]
    pub following: Option<LichessActivityFollowList>,
}

/// A study created.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessActivityStudy {
    /// The study id.
    pub id: String,
    /// The study name.
    pub name: String,
}

/// A team joined.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessActivityTeam {
    /// The team URL.
    pub url: String,
    /// The team name.
    pub name: String,
    /// The team flair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flair: Option<String>,
}

/// A forum post.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessActivityPost {
    /// The post URL.
    pub url: String,
    /// The start of the text.
    pub text: String,
}

/// Forum posts in one topic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessActivityTopic {
    /// The topic URL.
    pub topic_url: String,
    /// The topic name.
    pub topic_name: String,
    /// The posts.
    pub posts: Vec<LichessActivityPost>,
}

/// Patronage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessActivityPatron {
    /// How many months the user has been a patron.
    pub months: u32,
}
