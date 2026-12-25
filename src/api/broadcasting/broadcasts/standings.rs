//! DTOs for the players and teams of a broadcast tournament.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::LichessFideTimeControl;
use crate::model::{LichessColor, LichessTitle};

/// A player's results in a broadcast tournament.
/// `GET /broadcast/{id}/players`, `GET /broadcast/{id}/players/{playerId}`
///
/// `fide` and `games` are only sent when a single player is requested.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcastPlayerEntry {
    /// The player's name.
    pub name: String,
    /// The player's title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<LichessTitle>,
    /// The player's rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u32>,
    /// The player's FIDE id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fide_id: Option<u32>,
    /// The player's team.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team: Option<String>,
    /// The player's federation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fed: Option<String>,
    /// The score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
    /// Games played.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub played: Option<u32>,
    /// Rating changes, per time control.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating_diffs: Option<LichessBroadcastRatings>,
    /// Ratings at the time of the tournament, per time control.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ratings_map: Option<LichessBroadcastRatings>,
    /// Performance ratings, per time control.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performances: Option<HashMap<LichessFideTimeControl, LichessBroadcastPerformance>>,
    /// Tiebreak scores.
    #[serde(default)]
    pub tiebreaks: Vec<LichessBroadcastPlayerTiebreak>,
    /// The rank.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rank: Option<u32>,
    /// FIDE details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fide: Option<LichessBroadcastPlayerFide>,
    /// The games played.
    #[serde(default)]
    pub games: Vec<LichessBroadcastPlayerGame>,
}

/// One value (a rating or a rating change) per FIDE time control.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastRatings {
    /// The value for standard games.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standard: Option<i32>,
    /// The value for rapid games.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rapid: Option<i32>,
    /// The value for blitz games.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blitz: Option<i32>,
}

/// A performance rating.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcastPerformance {
    /// The performance rating.
    pub rating: i32,
    /// Whether too few games were played for it to be reliable.
    pub is_uncertain: bool,
}

/// A tiebreak score.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcastPlayerTiebreak {
    /// The tiebreak.
    pub extended_code: LichessBroadcastTiebreak,
    /// The tiebreak, in words.
    pub description: String,
    /// The score.
    pub points: f64,
}

/// A broadcast player's FIDE details.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastPlayerFide {
    /// Birth year.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<u32>,
    /// Current ratings, per time control.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ratings: Option<LichessBroadcastRatings>,
}

/// A broadcast player's opponent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcastOpponent {
    /// The player's name.
    pub name: String,
    /// The player's title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<LichessTitle>,
    /// The player's rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u32>,
    /// The player's FIDE id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fide_id: Option<u32>,
    /// The player's team.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team: Option<String>,
    /// The player's federation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fed: Option<String>,
}

/// A game played by a broadcast player.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastPlayerGame {
    /// The round id.
    pub round: String,
    /// The game id.
    pub id: String,
    /// The opponent.
    pub opponent: LichessBroadcastOpponent,
    /// The player's color.
    pub color: LichessColor,
    /// The result, once finished.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<LichessBroadcastResult>,
    /// The points under custom scoring.
    #[serde(
        rename = "customPoints",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub custom_points: Option<f64>,
    /// The rating change.
    #[serde(
        rename = "ratingDiff",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub rating_diff: Option<i32>,
    /// The FIDE rating category.
    #[serde(rename = "fideTC")]
    pub fide_tc: LichessFideTimeControl,
    /// Whether the game is being played.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ongoing: Option<bool>,
}

/// A tiebreak, by its extended code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum LichessBroadcastTiebreak {
    /// Average of opponents' Buchholz.
    #[serde(rename = "AOB")]
    Aob,
    /// Average perfect performance of opponents.
    #[serde(rename = "APPO")]
    Appo,
    /// Average performance rating of opponents.
    #[serde(rename = "APRO")]
    Apro,
    /// Average rating of opponents.
    #[serde(rename = "ARO")]
    Aro,
    /// Average rating of opponents, cutting the lowest.
    #[serde(rename = "ARO-C1")]
    AroC1,
    /// Average rating of opponents, cutting the two lowest.
    #[serde(rename = "ARO-C2")]
    AroC2,
    /// Average rating of opponents, cutting the lowest and the highest.
    #[serde(rename = "ARO-M1")]
    AroM1,
    /// Average rating of opponents, cutting the two lowest and the two highest.
    #[serde(rename = "ARO-M2")]
    AroM2,
    /// Buchholz.
    #[serde(rename = "BH")]
    Bh,
    /// Buchholz, cutting the lowest.
    #[serde(rename = "BH-C1")]
    BhC1,
    /// Buchholz, cutting the two lowest.
    #[serde(rename = "BH-C2")]
    BhC2,
    /// Buchholz, cutting the lowest and the highest.
    #[serde(rename = "BH-M1")]
    BhM1,
    /// Buchholz, cutting the two lowest and the two highest.
    #[serde(rename = "BH-M2")]
    BhM2,
    /// Games played with Black.
    #[serde(rename = "BPG")]
    Bpg,
    /// Games won with Black.
    #[serde(rename = "BWG")]
    Bwg,
    /// Direct encounter.
    #[serde(rename = "DE")]
    De,
    /// Fore Buchholz.
    #[serde(rename = "FB")]
    Fb,
    /// Fore Buchholz, cutting the lowest.
    #[serde(rename = "FB-C1")]
    FbC1,
    /// Fore Buchholz, cutting the two lowest.
    #[serde(rename = "FB-C2")]
    FbC2,
    /// Fore Buchholz, cutting the lowest and the highest.
    #[serde(rename = "FB-M1")]
    FbM1,
    /// Fore Buchholz, cutting the two lowest and the two highest.
    #[serde(rename = "FB-M2")]
    FbM2,
    /// Koya system.
    #[serde(rename = "KS")]
    Ks,
    /// Progressive score.
    #[serde(rename = "PS")]
    Ps,
    /// Progressive score, cutting the lowest.
    #[serde(rename = "PS-C1")]
    PsC1,
    /// Progressive score, cutting the two lowest.
    #[serde(rename = "PS-C2")]
    PsC2,
    /// Progressive score, cutting the lowest and the highest.
    #[serde(rename = "PS-M1")]
    PsM1,
    /// Progressive score, cutting the two lowest and the two highest.
    #[serde(rename = "PS-M2")]
    PsM2,
    /// Perfect tournament performance.
    #[serde(rename = "PTP")]
    Ptp,
    /// Sonneborn-Berger.
    #[serde(rename = "SB")]
    Sb,
    /// Sonneborn-Berger, cutting the lowest.
    #[serde(rename = "SB-C1")]
    SbC1,
    /// Sonneborn-Berger, cutting the two lowest.
    #[serde(rename = "SB-C2")]
    SbC2,
    /// Sonneborn-Berger, cutting the lowest and the highest.
    #[serde(rename = "SB-M1")]
    SbM1,
    /// Sonneborn-Berger, cutting the two lowest and the two highest.
    #[serde(rename = "SB-M2")]
    SbM2,
    /// Tournament performance rating.
    #[serde(rename = "TPR")]
    Tpr,
    /// Games won.
    #[serde(rename = "WON")]
    Won,
}

/// A team's standing in a broadcast tournament.
/// `GET /broadcast/{id}/teams/standings`
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessBroadcastTeamStanding {
    /// The team name.
    pub name: String,
    /// Match points.
    pub mp: f64,
    /// Game points.
    pub gp: f64,
    /// The average rating of the team's players.
    #[serde(
        rename = "averageRating",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub average_rating: Option<u32>,
    /// The matches played.
    #[serde(default)]
    pub matches: Vec<LichessBroadcastTeamMatch>,
    /// The players.
    #[serde(default)]
    pub players: Vec<LichessBroadcastPlayerEntry>,
}

/// A match played by a team in a broadcast tournament.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessBroadcastTeamMatch {
    /// The round id.
    pub round_id: String,
    /// The opposing team.
    pub opponent: String,
    /// Match points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mp: Option<f64>,
    /// Game points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gp: Option<f64>,
    /// The result, once finished.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<LichessBroadcastResult>,
}

/// The result of a finished broadcast game or team match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum LichessBroadcastResult {
    /// A win.
    #[serde(rename = "1")]
    Win,
    /// A draw.
    #[serde(rename = "1/2")]
    Draw,
    /// A loss.
    #[serde(rename = "0")]
    Loss,
}
