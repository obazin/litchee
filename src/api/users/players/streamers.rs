//! Streamer DTOs for the Users API: live streamers and approved channels.
//!
//! The endpoint accessors live on [`UsersApi`](super::UsersApi); these are the
//! `Lichess*` types they return.

use serde::{Deserialize, Serialize};

use crate::model::LichessLightUser;

/// The stream details of a [`LichessLiveStreamer`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessStreamDetails {
    /// The streaming service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<LichessStreamingService>,
    /// The stream title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The stream language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

/// A currently-live streamer. `GET /api/streamer/live`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessLiveStreamer {
    /// The streamer's light user info.
    #[serde(flatten)]
    pub user: LichessLightUser,
    /// The current stream details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<LichessStreamDetails>,
    /// The streamer's profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub streamer: Option<LichessStreamerProfile>,
}

/// An approved streamer and their channel ids. `GET /api/streamer/channels`
///
/// Admin-only; lists approved streamers whether or not they are currently live.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessApprovedStreamer {
    /// The streamer's user id.
    #[serde(rename = "_id")]
    pub id: String,
    /// The streamer's homepage featuring tier (0–10).
    pub tier: u8,
    /// The Twitch user id; absent when the streamer has no Twitch channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub twitch: Option<String>,
    /// The `YouTube` channel id; absent when the streamer has no `YouTube` channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub youtube: Option<String>,
}

/// A streaming service.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum LichessStreamingService {
    /// Twitch.
    Twitch,
    /// `YouTube`.
    YouTube,
}

/// A streamer's profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessStreamerProfile {
    /// The display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The headline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headline: Option<String>,
    /// The description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The Twitch channel URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub twitch: Option<String>,
    /// The `YouTube` channel URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub youtube: Option<String>,
    /// The picture URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_live_streamer_with_flattened_user() {
        let json = r#"{"id":"a","name":"A","stream":{"service":"twitch","status":"Live!"}}"#;
        let streamer: LichessLiveStreamer = serde_json::from_str(json).unwrap();
        assert_eq!(streamer.user.id, "a");
        assert_eq!(
            streamer.stream.unwrap().service,
            Some(LichessStreamingService::Twitch)
        );
    }

    #[test]
    fn parses_approved_streamer_channel() {
        let json = r#"{"_id":"ana","tier":2,"twitch":"lichessdotorg"}"#;
        let streamer: LichessApprovedStreamer = serde_json::from_str(json).unwrap();
        assert_eq!(streamer.id, "ana");
        assert_eq!(streamer.tier, 2);
        assert_eq!(streamer.twitch.as_deref(), Some("lichessdotorg"));
        assert_eq!(streamer.youtube, None);
    }
}
