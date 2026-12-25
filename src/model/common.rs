//! Cross-cutting primitive types used across many concerns.

use serde::{Deserialize, Serialize};

/// A side of the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LichessColor {
    /// The white pieces (the conventional default, e.g. the side to move first).
    #[default]
    White,
    /// The black pieces.
    Black,
}

/// A time-control speed category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum LichessSpeed {
    /// Ultra-bullet (extremely fast).
    UltraBullet,
    /// Bullet.
    Bullet,
    /// Blitz.
    Blitz,
    /// Rapid.
    Rapid,
    /// Classical.
    Classical,
    /// Correspondence (days per move).
    Correspondence,
}

impl LichessSpeed {
    /// The wire representation, e.g. `"ultraBullet"` — matches the serde
    /// `camelCase` encoding. Useful for building query strings.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            LichessSpeed::UltraBullet => "ultraBullet",
            LichessSpeed::Bullet => "bullet",
            LichessSpeed::Blitz => "blitz",
            LichessSpeed::Rapid => "rapid",
            LichessSpeed::Classical => "classical",
            LichessSpeed::Correspondence => "correspondence",
        }
    }

    /// Parses a speed from its wire representation.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "ultraBullet" => Some(LichessSpeed::UltraBullet),
            "bullet" => Some(LichessSpeed::Bullet),
            "blitz" => Some(LichessSpeed::Blitz),
            "rapid" => Some(LichessSpeed::Rapid),
            "classical" => Some(LichessSpeed::Classical),
            "correspondence" => Some(LichessSpeed::Correspondence),
            _ => None,
        }
    }
}

/// A chess variant key as used throughout the API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum LichessVariantKey {
    /// Standard chess.
    Standard,
    /// Chess960 (Fischer random).
    Chess960,
    /// Crazyhouse.
    Crazyhouse,
    /// Antichess.
    Antichess,
    /// Atomic.
    Atomic,
    /// Horde.
    Horde,
    /// King of the Hill.
    KingOfTheHill,
    /// Racing Kings.
    RacingKings,
    /// Three-check.
    ThreeCheck,
    /// A game started from a custom position.
    FromPosition,
}

/// A chess variant described by its key and display names (the spec's `Variant`
/// object), as found in game-stream events and ongoing-game listings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessVariantInfo {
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

/// The trivial `{ "ok": true }` acknowledgement some endpoints return.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LichessOk {
    /// Always `true` on success.
    pub ok: bool,
}

/// A rated category: a speed for standard chess, or a variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub enum LichessPerfType {
    /// Ultra-bullet.
    UltraBullet,
    /// Bullet.
    Bullet,
    /// Blitz.
    Blitz,
    /// Rapid.
    Rapid,
    /// Classical.
    Classical,
    /// Correspondence.
    Correspondence,
    /// Chess960.
    Chess960,
    /// Crazyhouse.
    Crazyhouse,
    /// Antichess.
    Antichess,
    /// Atomic.
    Atomic,
    /// Horde.
    Horde,
    /// King of the Hill.
    KingOfTheHill,
    /// Racing Kings.
    RacingKings,
    /// Three-check.
    ThreeCheck,
}

impl LichessPerfType {
    /// The wire representation, e.g. `"ultraBullet"`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::UltraBullet => "ultraBullet",
            Self::Bullet => "bullet",
            Self::Blitz => "blitz",
            Self::Rapid => "rapid",
            Self::Classical => "classical",
            Self::Correspondence => "correspondence",
            Self::Chess960 => "chess960",
            Self::Crazyhouse => "crazyhouse",
            Self::Antichess => "antichess",
            Self::Atomic => "atomic",
            Self::Horde => "horde",
            Self::KingOfTheHill => "kingOfTheHill",
            Self::RacingKings => "racingKings",
            Self::ThreeCheck => "threeCheck",
        }
    }
}

/// How a game was created.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum LichessGameSource {
    /// The lobby.
    Lobby,
    /// A challenge between players.
    Friend,
    /// A game against the computer.
    Ai,
    /// Created through the API.
    Api,
    /// An arena tournament (legacy key).
    Tournament,
    /// A custom position.
    Position,
    /// An imported game.
    Import,
    /// A game imported while being played.
    ImportLive,
    /// A simultaneous exhibition.
    Simul,
    /// A broadcast.
    Relay,
    /// A lobby pool.
    Pool,
    /// An arena tournament.
    Arena,
    /// A swiss tournament.
    Swiss,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_uses_lowercase() {
        assert_eq!(
            serde_json::to_string(&LichessColor::Black).unwrap(),
            "\"black\""
        );
    }

    #[test]
    fn speed_uses_camel_case() {
        assert_eq!(
            serde_json::from_str::<LichessSpeed>("\"ultraBullet\"").unwrap(),
            LichessSpeed::UltraBullet
        );
    }

    #[test]
    fn variant_key_uses_camel_case() {
        assert_eq!(
            serde_json::to_string(&LichessVariantKey::KingOfTheHill).unwrap(),
            "\"kingOfTheHill\""
        );
        assert_eq!(
            serde_json::from_str::<LichessVariantKey>("\"chess960\"").unwrap(),
            LichessVariantKey::Chess960
        );
    }

    #[test]
    fn perf_type_wire_names_match_serde() {
        for perf in [
            LichessPerfType::UltraBullet,
            LichessPerfType::Bullet,
            LichessPerfType::Blitz,
            LichessPerfType::Rapid,
            LichessPerfType::Classical,
            LichessPerfType::Correspondence,
            LichessPerfType::Chess960,
            LichessPerfType::Crazyhouse,
            LichessPerfType::Antichess,
            LichessPerfType::Atomic,
            LichessPerfType::Horde,
            LichessPerfType::KingOfTheHill,
            LichessPerfType::RacingKings,
            LichessPerfType::ThreeCheck,
        ] {
            assert_eq!(serde_json::to_value(perf).unwrap(), perf.as_str());
        }
    }

    #[test]
    fn speed_wire_names_round_trip() {
        for speed in [
            LichessSpeed::UltraBullet,
            LichessSpeed::Bullet,
            LichessSpeed::Blitz,
            LichessSpeed::Rapid,
            LichessSpeed::Classical,
            LichessSpeed::Correspondence,
        ] {
            assert_eq!(serde_json::to_value(speed).unwrap(), speed.as_str());
            assert_eq!(LichessSpeed::parse(speed.as_str()), Some(speed));
        }
        assert_eq!(LichessSpeed::parse("hyper"), None);
    }

    #[test]
    fn game_source_uses_lowercase() {
        let source: LichessGameSource = serde_json::from_str("\"importlive\"").unwrap();
        assert_eq!(source, LichessGameSource::ImportLive);
    }
}
