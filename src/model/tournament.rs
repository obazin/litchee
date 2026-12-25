//! Types shared by the arena and swiss tournament concerns.

use serde::{Deserialize, Serialize};

/// The lifecycle stage of an arena or swiss tournament.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum LichessTournamentStatus {
    /// Not started yet.
    Created,
    /// In progress.
    Started,
    /// Finished.
    Finished,
}

impl LichessTournamentStatus {
    /// The numeric code arena endpoints use (10, 20, or 30).
    #[must_use]
    pub fn code(self) -> u32 {
        match self {
            Self::Created => 10,
            Self::Started => 20,
            Self::Finished => 30,
        }
    }

    /// Finds the status for a numeric arena code.
    #[must_use]
    pub fn from_code(code: u32) -> Option<Self> {
        match code {
            10 => Some(Self::Created),
            20 => Some(Self::Started),
            30 => Some(Self::Finished),
            _ => None,
        }
    }
}

/// Serde adapter for arena payloads, which carry the status as its numeric code.
pub(crate) mod status_code {
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

    use super::LichessTournamentStatus;

    /// Serializes the status as its numeric code.
    #[allow(clippy::ref_option, clippy::trivially_copy_pass_by_ref)] // the signature serde's `with` calls
    pub(crate) fn serialize<S: Serializer>(
        status: &Option<LichessTournamentStatus>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        status
            .map(LichessTournamentStatus::code)
            .serialize(serializer)
    }

    /// Reads the status from its numeric code, rejecting unknown codes.
    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<LichessTournamentStatus>, D::Error> {
        let Some(code) = Option::<u32>::deserialize(deserializer)? else {
            return Ok(None);
        };
        LichessTournamentStatus::from_code(code)
            .map(Some)
            .ok_or_else(|| D::Error::custom(format!("unknown tournament status code {code}")))
    }
}

/// Whether the authenticated user meets one entry condition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessVerdict {
    /// The condition, in words.
    pub condition: String,
    /// `ok`, or why the condition is not met.
    pub verdict: String,
}

/// Whether the authenticated user may enter a tournament.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessVerdicts {
    /// Whether every condition is met.
    pub accepted: bool,
    /// The verdict on each condition.
    pub list: Vec<LichessVerdict>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_codes_round_trip() {
        for status in [
            LichessTournamentStatus::Created,
            LichessTournamentStatus::Started,
            LichessTournamentStatus::Finished,
        ] {
            assert_eq!(
                LichessTournamentStatus::from_code(status.code()),
                Some(status)
            );
        }
        assert_eq!(LichessTournamentStatus::from_code(15), None);
    }
}
