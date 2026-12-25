//! DTOs for the Swiss Tournaments API.

use serde::{Deserialize, Serialize};

use crate::model::{LichessTitle, LichessTournamentStatus, LichessVariantKey, LichessVerdicts};

/// A swiss clock (`limit` + `increment`, in seconds).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessSwissClock {
    /// Initial time in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Increment per move in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub increment: Option<u32>,
}

/// When the next round of a swiss starts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessSwissNextRound {
    /// Absolute start time, as the ISO 8601 / RFC 3339 timestamp Lichess
    /// sends (e.g. `2026-12-05T23:30:00Z`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    /// Seconds until the next round starts.
    #[serde(rename = "in", default, skip_serializing_if = "Option::is_none")]
    pub in_seconds: Option<i64>,
}

/// A swiss tournament.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessSwiss {
    /// The tournament id.
    pub id: String,
    /// The creator's username.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    /// Start time, as the ISO 8601 / RFC 3339 timestamp Lichess sends
    /// (e.g. `2026-12-05T23:30:00Z`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<String>,
    /// The tournament name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The clock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock: Option<LichessSwissClock>,
    /// The variant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<LichessVariantKey>,
    /// The current round number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round: Option<u32>,
    /// The total number of rounds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nb_rounds: Option<u32>,
    /// The number of players.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nb_players: Option<u32>,
    /// The number of ongoing games.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nb_ongoing: Option<u32>,
    /// The lifecycle stage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<LichessTournamentStatus>,
    /// Whether the tournament is rated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rated: Option<bool>,
    /// When the next round starts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_round: Option<LichessSwissNextRound>,
    /// Aggregate statistics, once finished.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stats: Option<LichessSwissStats>,
    /// Whether the authenticated user may enter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verdicts: Option<LichessVerdicts>,
}

/// One entry in a swiss results stream.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessSwissResult {
    /// The player's final rank.
    pub rank: u32,
    /// The player's points.
    pub points: f64,
    /// The player's tie-break score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tie_break: Option<f64>,
    /// The player's rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u32>,
    /// The player's username.
    pub username: String,
    /// The player's title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<LichessTitle>,
    /// The player's tournament performance rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performance: Option<u32>,
    /// Whether the player is absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub absent: Option<bool>,
}

/// Aggregate statistics of a finished swiss.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessSwissStats {
    /// Games played.
    pub games: u32,
    /// Games won by White.
    pub white_wins: u32,
    /// Games won by Black.
    pub black_wins: u32,
    /// Drawn games.
    pub draws: u32,
    /// Byes.
    pub byes: u32,
    /// Absences.
    pub absences: u32,
    /// The average rating.
    pub average_rating: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_swiss_with_next_round() {
        let json = r#"{"id":"abc","name":"Weekly","clock":{"limit":300,"increment":0},
            "startsAt":"2026-12-05T23:30:00Z","variant":"standard","round":2,
            "nbRounds":7,"nbPlayers":40,"status":"started","rated":true,
            "nextRound":{"at":"2026-12-06T00:10:00Z","in":120}}"#;
        let swiss: LichessSwiss = serde_json::from_str(json).unwrap();
        assert_eq!(swiss.nb_rounds, Some(7));
        assert_eq!(swiss.starts_at.as_deref(), Some("2026-12-05T23:30:00Z"));
        let next_round = swiss.next_round.unwrap();
        assert_eq!(next_round.at.as_deref(), Some("2026-12-06T00:10:00Z"));
        assert_eq!(next_round.in_seconds, Some(120));
    }

    #[test]
    fn parses_the_spec_example_of_a_team_swiss() {
        // Verbatim shape of the spec's teams-getTeamSwissTournaments example,
        // unknown fields (`verdicts`) included.
        let json = r#"{"id":"usXSLMmf","createdBy":"lichess","startsAt":"2026-12-05T23:30:00Z",
            "name":"Rapid Increment","clock":{"limit":480,"increment":2},"variant":"standard",
            "round":0,"nbRounds":7,"nbPlayers":0,"nbOngoing":0,"status":"created",
            "nextRound":{"at":"2026-12-05T23:30:00Z","in":328225},
            "verdicts":{"list":[{"condition":"Play your games","verdict":"ok"}],"accepted":true},
            "rated":true}"#;
        let swiss: LichessSwiss = serde_json::from_str(json).unwrap();
        assert_eq!(swiss.starts_at.as_deref(), Some("2026-12-05T23:30:00Z"));
        assert_eq!(swiss.clock.and_then(|clock| clock.increment), Some(2));
    }

    #[test]
    fn parses_swiss_result_with_fractional_points() {
        let json = r#"{"rank":1,"points":5.5,"tieBreak":18.0,"username":"A","rating":2400}"#;
        let result: LichessSwissResult = serde_json::from_str(json).unwrap();
        assert!((result.points - 5.5).abs() < f64::EPSILON);
    }
}
