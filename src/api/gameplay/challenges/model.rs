//! DTOs for the Challenges API.

use serde::{Deserialize, Serialize};

use crate::api::gameplay::games::LichessGameStatus;
use crate::model::{
    LichessColor, LichessGameSource, LichessSpeed, LichessTitle, LichessVariantInfo,
    LichessVariantKey,
};

/// The lifecycle status of a challenge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum LichessChallengeStatus {
    /// Created and pending.
    Created,
    /// The destination user is offline.
    Offline,
    /// Canceled by the challenger.
    Canceled,
    /// Declined by the destination user.
    Declined,
    /// Accepted; a game has started.
    Accepted,
}

/// The requested color of a challenge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum LichessChallengeColor {
    /// Play as white.
    White,
    /// Play as black.
    Black,
    /// Random color.
    Random,
}

/// A user involved in a challenge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessChallengeUser {
    /// The user id.
    pub id: String,
    /// The display name.
    pub name: String,
    /// The user's rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u32>,
    /// The user's title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<LichessTitle>,
    /// Whether the rating is provisional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provisional: Option<bool>,
    /// Whether the user is online.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub online: Option<bool>,
    /// The user's network lag in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lag: Option<u32>,
    /// The user's flair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flair: Option<String>,
    /// Deprecated patron flag; prefer [`patron_color`](Self::patron_color).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patron: Option<bool>,
    /// The chosen Patron wing color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patron_color: Option<u8>,
}

/// The time control of a challenge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
#[non_exhaustive]
pub enum LichessTimeControl {
    /// A real-time clock.
    Clock {
        /// Initial time in seconds.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limit: Option<u32>,
        /// Increment per move in seconds.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        increment: Option<u32>,
        /// Human-readable form (e.g. `"5+2"`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        show: Option<String>,
    },
    /// A correspondence time control.
    Correspondence {
        /// Days per turn.
        #[serde(
            rename = "daysPerTurn",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        days_per_turn: Option<u32>,
    },
    /// No time limit.
    Unlimited,
}

/// Display info for a challenge's perf.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessChallengePerf {
    /// The perf icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The perf name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Variant details for a challenge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessChallengeVariant {
    /// The variant key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<LichessVariantKey>,
    /// The full variant name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// A short variant name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short: Option<String>,
}

/// A challenge between two players.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessChallenge {
    /// The challenge id.
    pub id: String,
    /// The challenge URL.
    pub url: String,
    /// The status.
    pub status: LichessChallengeStatus,
    /// The challenger (absent for open challenges).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub challenger: Option<LichessChallengeUser>,
    /// The destination user (absent for open challenges).
    #[serde(default)]
    pub dest_user: Option<LichessChallengeUser>,
    /// The variant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<LichessChallengeVariant>,
    /// Whether the game would be rated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rated: Option<bool>,
    /// The speed category.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<LichessSpeed>,
    /// The time control.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_control: Option<LichessTimeControl>,
    /// The requested color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<LichessChallengeColor>,
    /// The resolved color, if random has been settled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_color: Option<LichessColor>,
    /// Perf display info.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perf: Option<LichessChallengePerf>,
    /// The direction relative to the authenticated user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<LichessChallengeDirection>,
    /// The initial FEN, for custom positions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initial_fen: Option<String>,
    /// The id of the game this is a rematch of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rematch_of: Option<String>,
    /// Why the challenge was declined, in words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decline_reason: Option<String>,
    /// Why the challenge was declined.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decline_reason_key: Option<LichessDeclineReason>,
}

/// The incoming and outgoing challenges for the authenticated user.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessChallenges {
    /// Challenges sent to the user.
    #[serde(rename = "in", default)]
    pub incoming: Vec<LichessChallenge>,
    /// Challenges sent by the user.
    #[serde(rename = "out", default)]
    pub outgoing: Vec<LichessChallenge>,
}

/// An open challenge that anyone can accept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessOpenChallenge {
    /// The challenge id.
    pub id: String,
    /// The challenge URL.
    pub url: String,
    /// The status.
    pub status: LichessChallengeStatus,
    /// Whether the game would be rated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rated: Option<bool>,
    /// The variant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<LichessChallengeVariant>,
    /// The time control.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_control: Option<LichessTimeControl>,
    /// URL for the player taking white.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url_white: Option<String>,
    /// URL for the player taking black.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url_black: Option<String>,
    /// The speed category.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<LichessSpeed>,
    /// The requested color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<LichessChallengeColor>,
    /// The resolved color, if random has been settled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_color: Option<LichessColor>,
    /// Perf display info.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perf: Option<LichessChallengePerf>,
    /// The initial FEN, for custom positions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initial_fen: Option<String>,
    /// Who may accept the challenge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open: Option<LichessOpenChallengeUsers>,
}

/// Which way a challenge goes, relative to the authenticated user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum LichessChallengeDirection {
    /// Received.
    In,
    /// Sent.
    Out,
}

/// Why a challenge is declined.
///
/// Lichess takes these keys in camel case but sends them back in lower case;
/// both spellings are read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum LichessDeclineReason {
    /// Not accepting challenges at the moment.
    Generic,
    /// Not the right time; ask again later.
    Later,
    /// The time control is too fast.
    #[serde(alias = "toofast")]
    TooFast,
    /// The time control is too slow.
    #[serde(alias = "tooslow")]
    TooSlow,
    /// The time control is not accepted.
    #[serde(alias = "timecontrol")]
    TimeControl,
    /// Only rated challenges are accepted.
    Rated,
    /// Only casual challenges are accepted.
    Casual,
    /// Only standard chess is accepted.
    Standard,
    /// This variant is not accepted.
    Variant,
    /// Challenges from bots are not accepted.
    #[serde(alias = "nobot")]
    NoBot,
    /// Only challenges from bots are accepted.
    #[serde(alias = "onlybot")]
    OnlyBot,
}

/// An extra rule for a game created through the API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(clippy::enum_variant_names)] // the wire names all start with `no`
#[non_exhaustive]
pub enum GameRule {
    /// Players cannot abort the game.
    NoAbort,
    /// Players cannot offer a rematch.
    NoRematch,
    /// Players cannot give time to their opponent.
    NoGiveTime,
    /// Players cannot claim the win when the opponent leaves.
    NoClaimWin,
    /// Players cannot agree to an early draw.
    NoEarlyDraw,
}

impl GameRule {
    /// The wire representation, e.g. `"noAbort"`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoAbort => "noAbort",
            Self::NoRematch => "noRematch",
            Self::NoGiveTime => "noGiveTime",
            Self::NoClaimWin => "noClaimWin",
            Self::NoEarlyDraw => "noEarlyDraw",
        }
    }
}

impl GameRule {
    /// Comma-joins rules into the wire form, or `None` when there are none.
    pub(crate) fn join(rules: &[Self]) -> Option<String> {
        let names: Vec<&str> = rules.iter().map(|rule| rule.as_str()).collect();
        (!names.is_empty()).then(|| names.join(","))
    }
}

/// Who may accept an open challenge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessOpenChallengeUsers {
    /// The ids of the two players, when restricted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_ids: Option<Vec<String>>,
}

/// A game started against the Lichess AI. `POST /api/challenge/ai`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessAiGame {
    /// The game id.
    pub id: String,
    /// The full game id (includes the player token).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub full_id: Option<String>,
    /// The variant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<LichessVariantInfo>,
    /// The speed category.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<LichessSpeed>,
    /// The perf key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perf: Option<String>,
    /// Whether the game is rated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rated: Option<bool>,
    /// The current position (FEN).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fen: Option<String>,
    /// The number of plies played.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turns: Option<u32>,
    /// The game source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<LichessGameSource>,
    /// The game status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<LichessGameStatus>,
    /// Creation time (Unix milliseconds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<i64>,
    /// The side to move.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player: Option<LichessColor>,
}

/// How a challenge ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum LichessChallengeOutcome {
    /// Accepted.
    Accepted,
    /// Declined.
    Declined,
    /// Canceled.
    Canceled,
}

/// An update on a challenge kept alive by its stream.
/// `POST /api/challenge/{username}` with `keepAliveStream`
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(from = "RawChallengeUpdate")]
#[non_exhaustive]
pub enum LichessChallengeUpdate {
    /// The challenge was created (boxed: much larger than the other variant).
    Created(Box<LichessChallenge>),
    /// The challenge ended; nothing follows.
    Done(LichessChallengeOutcome),
}

/// The wire forms of a [`LichessChallengeUpdate`]. The spec documents only
/// `done`, so the challenge is read both bare and under a `challenge` key.
#[derive(Deserialize)]
#[serde(untagged)]
enum RawChallengeUpdate {
    /// The final message.
    Done { done: LichessChallengeOutcome },
    /// The challenge under a key.
    Wrapped { challenge: Box<LichessChallenge> },
    /// The challenge itself.
    Bare(Box<LichessChallenge>),
}

impl From<RawChallengeUpdate> for LichessChallengeUpdate {
    fn from(raw: RawChallengeUpdate) -> Self {
        match raw {
            RawChallengeUpdate::Done { done } => Self::Done(done),
            RawChallengeUpdate::Wrapped { challenge } | RawChallengeUpdate::Bare(challenge) => {
                Self::Created(challenge)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_challenge_with_clock_time_control() {
        let json = r#"{"id":"H9fIRZUk","url":"https://lichess.org/game/H9fIRZUk",
            "status":"created","challenger":{"id":"bot1","name":"Bot1","rating":1500},
            "destUser":{"id":"bobby","name":"Bobby"},"rated":true,"speed":"rapid",
            "timeControl":{"type":"clock","limit":600,"increment":0,"show":"10+0"},
            "color":"random","finalColor":"black","direction":"out"}"#;
        let challenge: LichessChallenge = serde_json::from_str(json).unwrap();
        assert_eq!(challenge.id, "H9fIRZUk");
        assert_eq!(challenge.url, "https://lichess.org/game/H9fIRZUk");
        assert_eq!(challenge.color, Some(LichessChallengeColor::Random));
        assert_eq!(
            challenge.time_control,
            Some(LichessTimeControl::Clock {
                limit: Some(600),
                increment: Some(0),
                show: Some("10+0".to_owned()),
            })
        );
    }

    #[test]
    fn parses_challenge_list_in_out() {
        let json = r#"{"in":[],"out":[{"id":"x","url":"u","status":"created"}]}"#;
        let challenges: LichessChallenges = serde_json::from_str(json).unwrap();
        assert_eq!(challenges.incoming, []);
        assert_eq!(challenges.outgoing.len(), 1);
    }

    #[test]
    fn decline_reason_reads_both_spellings() {
        for json in ["\"tooFast\"", "\"toofast\""] {
            let reason: LichessDeclineReason = serde_json::from_str(json).unwrap();
            assert_eq!(reason, LichessDeclineReason::TooFast);
        }
    }

    #[test]
    fn game_rules_are_comma_joined() {
        let rules = [GameRule::NoAbort, GameRule::NoEarlyDraw];
        assert_eq!(
            GameRule::join(&rules).as_deref(),
            Some("noAbort,noEarlyDraw")
        );
        assert_eq!(GameRule::join(&[]), None);
    }

    #[test]
    fn challenge_update_reads_every_form() {
        let bare = r#"{"id":"c1","url":"u","status":"created"}"#;
        let wrapped = format!(r#"{{"challenge":{bare}}}"#);
        for json in [bare, &wrapped] {
            let update: LichessChallengeUpdate = serde_json::from_str(json).unwrap();
            assert!(
                matches!(update, LichessChallengeUpdate::Created(challenge) if challenge.id == "c1")
            );
        }
        let done: LichessChallengeUpdate = serde_json::from_str(r#"{"done":"declined"}"#).unwrap();
        assert_eq!(
            done,
            LichessChallengeUpdate::Done(LichessChallengeOutcome::Declined)
        );
    }
}
