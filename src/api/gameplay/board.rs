//! The Board API: play games with a physical or third-party board.
//!
//! Reached through [`LichessClient::board`].

use std::collections::HashMap;

use futures_util::stream::BoxStream;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::api::gameplay::challenges::{LichessChallenge, LichessChallengeColor};
use crate::api::gameplay::games::{
    LichessGameChatMessage, LichessGameStatus, LichessGameStatusName,
};
use crate::client::LichessClient;
use crate::config::Host;
use crate::error::Result;
use crate::http;
use crate::model::{
    LichessColor, LichessGameSource, LichessSpeed, LichessTitle, LichessVariantKey,
};
// Kept reachable at its historical path now that the type lives in the shared model.
pub use crate::model::LichessVariantInfo;

/// Form body for posting a chat message. Shared with the Bot API.
#[derive(Debug, Serialize)]
pub(crate) struct ChatForm<'a> {
    pub(crate) room: LichessChatRoom,
    pub(crate) text: &'a str,
}

/// Accessor for the Board API.
#[derive(Debug)]
pub struct BoardApi<'a> {
    client: &'a LichessClient,
}

impl<'a> BoardApi<'a> {
    /// Binds the accessor to a client.
    pub(crate) fn new(client: &'a LichessClient) -> Self {
        Self { client }
    }

    /// Streams the state of a board game.
    ///
    /// `GET /api/board/game/stream/{gameId}`
    pub async fn stream_game(
        &self,
        game_id: &str,
    ) -> Result<BoxStream<'static, Result<LichessBoardEvent>>> {
        let path = format!("/api/board/game/stream/{}", http::segment(game_id));
        let request = self.client.request(Method::GET, Host::Default, &path);
        http::stream(request, self.client.max_line_bytes()).await
    }

    /// Makes a move (optionally offering or agreeing to a draw).
    ///
    /// `POST /api/board/game/{gameId}/move/{move}`
    pub async fn make_move(
        &self,
        game_id: &str,
        chess_move: &str,
        offering_draw: bool,
    ) -> Result<()> {
        let path = format!(
            "/api/board/game/{}/move/{}",
            http::segment(game_id),
            http::segment(chess_move)
        );
        let request = self
            .client
            .request(Method::POST, Host::Default, &path)
            .query(&[("offeringDraw", offering_draw)]);
        http::ok(request).await
    }

    /// Aborts the game. `POST /api/board/game/{gameId}/abort`
    pub async fn abort(&self, game_id: &str) -> Result<()> {
        self.post_action(game_id, "abort").await
    }

    /// Resigns the game. `POST /api/board/game/{gameId}/resign`
    pub async fn resign(&self, game_id: &str) -> Result<()> {
        self.post_action(game_id, "resign").await
    }

    /// Claims victory when the opponent has left.
    /// `POST /api/board/game/{gameId}/claim-victory`
    pub async fn claim_victory(&self, game_id: &str) -> Result<()> {
        self.post_action(game_id, "claim-victory").await
    }

    /// Claims a draw when allowed. `POST /api/board/game/{gameId}/claim-draw`
    pub async fn claim_draw(&self, game_id: &str) -> Result<()> {
        self.post_action(game_id, "claim-draw").await
    }

    /// Goes berserk on an arena game. `POST /api/board/game/{gameId}/berserk`
    pub async fn berserk(&self, game_id: &str) -> Result<()> {
        self.post_action(game_id, "berserk").await
    }

    /// Accepts or declines a draw offer.
    /// `POST /api/board/game/{gameId}/draw/{accept}`
    pub async fn handle_draw(&self, game_id: &str, accept: bool) -> Result<()> {
        let path = format!(
            "/api/board/game/{}/draw/{}",
            http::segment(game_id),
            yes_no(accept)
        );
        http::ok(self.client.request(Method::POST, Host::Default, &path)).await
    }

    /// Accepts or declines a takeback proposal.
    /// `POST /api/board/game/{gameId}/takeback/{accept}`
    pub async fn handle_takeback(&self, game_id: &str, accept: bool) -> Result<()> {
        let path = format!(
            "/api/board/game/{}/takeback/{}",
            http::segment(game_id),
            yes_no(accept)
        );
        http::ok(self.client.request(Method::POST, Host::Default, &path)).await
    }

    /// Posts a message to the game chat.
    /// `POST /api/board/game/{gameId}/chat`
    pub async fn write_chat(&self, game_id: &str, room: LichessChatRoom, text: &str) -> Result<()> {
        let path = format!("/api/board/game/{}/chat", http::segment(game_id));
        let request = self
            .client
            .request(Method::POST, Host::Default, &path)
            .form(&ChatForm { room, text });
        http::ok(request).await
    }

    /// Streams the incoming events for the authenticated user (game starts and
    /// finishes, challenges). `GET /api/stream/event`
    ///
    /// Only one such stream can be active per token at a time.
    pub async fn stream_events(&self) -> Result<BoxStream<'static, Result<LichessIncomingEvent>>> {
        let request = self
            .client
            .request(Method::GET, Host::Default, "/api/stream/event");
        http::stream(request, self.client.max_line_bytes()).await
    }

    /// Reads the player chat of a board game.
    /// `GET /api/board/game/{gameId}/chat`
    pub async fn read_chat(&self, game_id: &str) -> Result<Vec<LichessGameChatMessage>> {
        let path = format!("/api/board/game/{}/chat", http::segment(game_id));
        let request = self.client.request(Method::GET, Host::Default, &path);
        http::json(request, "Vec<LichessGameChatMessage>").await
    }

    /// Creates a public seek to start a game with a random opponent.
    ///
    /// Hold the returned stream open to keep the seek active; dropping it
    /// cancels the seek. `POST /api/board/seek`
    #[must_use]
    pub fn seek(&self) -> SeekRequest<'_> {
        SeekRequest::new(self.client)
    }

    /// Issues a no-argument `POST` action on a board game.
    async fn post_action(&self, game_id: &str, action: &str) -> Result<()> {
        let path = format!(
            "/api/board/game/{}/{}",
            http::segment(game_id),
            http::segment(action)
        );
        http::ok(self.client.request(Method::POST, Host::Default, &path)).await
    }
}

/// Form body for a seek.
#[derive(Debug, Default, Serialize)]
struct SeekForm<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    rated: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    time: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    increment: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    days: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    variant: Option<LichessVariantKey>,
    #[serde(skip_serializing_if = "Option::is_none")]
    color: Option<LichessChallengeColor>,
    #[serde(rename = "ratingRange", skip_serializing_if = "Option::is_none")]
    rating_range: Option<&'a str>,
}

/// Builder for a [`BoardApi::seek`] request.
#[derive(Debug)]
pub struct SeekRequest<'a> {
    client: &'a LichessClient,
    form: SeekForm<'a>,
}

impl<'a> SeekRequest<'a> {
    /// Creates the request builder.
    fn new(client: &'a LichessClient) -> Self {
        Self {
            client,
            form: SeekForm::default(),
        }
    }

    /// Sets whether the game is rated.
    #[must_use]
    pub fn rated(mut self, rated: bool) -> Self {
        self.form.rated = Some(rated);
        self
    }

    /// Sets a real-time clock (initial minutes + increment seconds).
    #[must_use]
    pub fn clock(mut self, time_minutes: f32, increment_secs: u32) -> Self {
        self.form.time = Some(time_minutes);
        self.form.increment = Some(increment_secs);
        self
    }

    /// Sets days per turn for a correspondence seek.
    #[must_use]
    pub fn days(mut self, days: u32) -> Self {
        self.form.days = Some(days);
        self
    }

    /// Sets the variant.
    #[must_use]
    pub fn variant(mut self, variant: LichessVariantKey) -> Self {
        self.form.variant = Some(variant);
        self
    }

    /// Sets the color to play.
    #[must_use]
    pub fn color(mut self, color: LichessChallengeColor) -> Self {
        self.form.color = Some(color);
        self
    }

    /// Restricts opponents to this rating band, e.g. `"1500-1800"`.
    #[must_use]
    pub fn rating_range(mut self, range: &'a str) -> Self {
        self.form.rating_range = Some(range);
        self
    }

    /// Sends the seek, returning a stream to hold open: closing it cancels a
    /// real-time seek. Only a correspondence seek yields an item, its id.
    pub async fn send(self) -> Result<BoxStream<'static, Result<LichessSeek>>> {
        let request = self
            .client
            .request(Method::POST, Host::Default, "/api/board/seek")
            .form(&self.form);
        http::stream(request, self.client.max_line_bytes()).await
    }
}

impl LichessClient {
    /// Board API: play games with a physical or third-party board.
    #[must_use]
    pub fn board(&self) -> BoardApi<'_> {
        BoardApi::new(self)
    }
}

/// Renders a yes/no path segment for accept-style endpoints. Shared with the
/// Bot API.
pub(crate) fn yes_no(accept: bool) -> &'static str {
    if accept { "yes" } else { "no" }
}

/// A chat room within a game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum LichessChatRoom {
    /// The private chat between the two players.
    Player,
    /// The public spectator chat.
    Spectator,
}

/// A player as described in a game-stream event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessGameEventPlayer {
    /// The player's id (absent for AI players).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The player's display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The AI level, for computer players.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai_level: Option<u32>,
    /// The player's title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<LichessTitle>,
    /// The player's rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u32>,
    /// The rating change from this game (may be negative).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating_diff: Option<i32>,
    /// Whether the rating is provisional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provisional: Option<bool>,
}

/// Clock configuration in a game-stream event (milliseconds).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessGameEventClock {
    /// Initial time in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initial: Option<i64>,
    /// Increment in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub increment: Option<i64>,
}

/// First-move expiration info.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessGameExpiration {
    /// Milliseconds since the last move or game start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_millis: Option<i64>,
    /// Milliseconds each player has for their first move.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub millis_to_move: Option<i64>,
}

/// The current state of a game (mutable part of the stream).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessGameState {
    /// All moves so far, in UCI, space-separated.
    pub moves: String,
    /// White's remaining time in milliseconds.
    pub wtime: i64,
    /// Black's remaining time in milliseconds.
    pub btime: i64,
    /// White's increment in milliseconds.
    pub winc: i64,
    /// Black's increment in milliseconds.
    pub binc: i64,
    /// The game status.
    pub status: LichessGameStatusName,
    /// The winner's color, if the game is over.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub winner: Option<LichessColor>,
    /// Whether White is offering a draw.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wdraw: Option<bool>,
    /// Whether Black is offering a draw.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bdraw: Option<bool>,
    /// Whether White is proposing a takeback.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wtakeback: Option<bool>,
    /// Whether Black is proposing a takeback.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub btakeback: Option<bool>,
    /// First-move expiration info.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiration: Option<LichessGameExpiration>,
}

/// The full game data (immutable part), sent first in the stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessGameFull {
    /// The game id.
    pub id: String,
    /// The variant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<LichessVariantInfo>,
    /// The clock configuration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock: Option<LichessGameEventClock>,
    /// Whether the game is rated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rated: Option<bool>,
    /// Creation time (Unix milliseconds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<i64>,
    /// The white player.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub white: Option<LichessGameEventPlayer>,
    /// The black player.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub black: Option<LichessGameEventPlayer>,
    /// The initial FEN (`"startpos"` for standard starts).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initial_fen: Option<String>,
    /// The current game state.
    pub state: LichessGameState,
    /// Days per turn, for correspondence games.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_per_turn: Option<u32>,
    /// The arena tournament id, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tournament_id: Option<String>,
    /// The speed category.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<LichessSpeed>,
    /// Perf display info.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perf: Option<LichessGameEventPerf>,
}

/// A chat message in a game stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessChatLine {
    /// The room the message was sent in.
    pub room: LichessChatRoom,
    /// The sender's username.
    pub username: String,
    /// The message text.
    pub text: String,
}

/// Notification that the opponent has left (or returned).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessOpponentGone {
    /// Whether the opponent is currently gone.
    pub gone: bool,
    /// Seconds until a win can be claimed, if counting down.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_win_in_seconds: Option<u32>,
}

/// An event from a board/bot game stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum LichessBoardEvent {
    /// Full game data; always the first message.
    ///
    /// Boxed because it is much larger than the other variants.
    #[serde(rename = "gameFull")]
    GameFull(Box<LichessGameFull>),
    /// Current game state (sent on each move and on draw/takeback/end).
    #[serde(rename = "gameState")]
    GameState(LichessGameState),
    /// A chat message.
    #[serde(rename = "chatLine")]
    ChatLine(LichessChatLine),
    /// The opponent left or returned.
    #[serde(rename = "opponentGone")]
    OpponentGone(LichessOpponentGone),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_game_full_with_nested_state() {
        let json = r#"{"type":"gameFull","id":"g","rated":false,
            "white":{"id":"a","name":"A","rating":1700,"ratingDiff":8},
            "black":{"id":"b","name":"B","rating":1600,"ratingDiff":-8},
            "initialFen":"startpos",
            "state":{"type":"gameState","moves":"e2e4","wtime":900000,"btime":900000,
                     "winc":0,"binc":0,"status":"started"}}"#;
        let event: LichessBoardEvent = serde_json::from_str(json).unwrap();
        match event {
            LichessBoardEvent::GameFull(full) => {
                assert_eq!(full.id, "g");
                assert_eq!(full.state.moves, "e2e4");
                assert_eq!(full.white.unwrap().rating_diff, Some(8));
                assert_eq!(full.black.unwrap().rating_diff, Some(-8));
            }
            other => panic!("expected gameFull, got {other:?}"),
        }
    }

    #[test]
    fn parses_game_state_and_chat_events() {
        let state: LichessBoardEvent = serde_json::from_str(
            r#"{"type":"gameState","moves":"e2e4 e7e5","wtime":1,"btime":2,
                "winc":0,"binc":0,"status":"started"}"#,
        )
        .unwrap();
        assert!(matches!(state, LichessBoardEvent::GameState(_)));

        let chat: LichessBoardEvent = serde_json::from_str(
            r#"{"type":"chatLine","room":"player","username":"a","text":"hi"}"#,
        )
        .unwrap();
        match chat {
            LichessBoardEvent::ChatLine(line) => assert_eq!(line.room, LichessChatRoom::Player),
            other => panic!("expected chatLine, got {other:?}"),
        }
    }
}

/// A correspondence seek. `POST /api/board/seek`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessSeek {
    /// The seek id.
    pub id: String,
}

/// The opponent in a game referenced by an incoming event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessGameEventOpponent {
    /// The opponent's id (absent for the AI).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The opponent's display name.
    pub username: String,
    /// The opponent's rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u32>,
    /// The opponent's rating change, once finished.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating_diff: Option<i32>,
    /// The AI level, for computer opponents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai: Option<u32>,
}

/// Which APIs a game can be played with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessGameCompat {
    /// Whether the Bot API can play it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bot: Option<bool>,
    /// Whether the Board API can play it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board: Option<bool>,
}

/// Display info for a game's perf.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessGameEventPerf {
    /// The perf name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Summary info about a game referenced by an incoming event.
///
/// Typed common fields plus a lossless `other` map.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessGameEventInfo {
    /// The game id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The game id (duplicate of `id` in some events).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_id: Option<String>,
    /// The full game id (includes the player token).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub full_id: Option<String>,
    /// The authenticated user's color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<LichessColor>,
    /// The current position (FEN).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fen: Option<String>,
    /// The last move in UCI.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_move: Option<String>,
    /// The game source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<LichessGameSource>,
    /// The speed category.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<LichessSpeed>,
    /// Whether it is the user's turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_my_turn: Option<bool>,
    /// The game status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<LichessGameStatus>,
    /// The variant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<LichessVariantInfo>,
    /// The perf key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perf: Option<String>,
    /// Whether the game is rated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rated: Option<bool>,
    /// The authenticated user's rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u32>,
    /// The authenticated user's rating change, once finished.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating_diff: Option<i32>,
    /// Whether the user has moved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_moved: Option<bool>,
    /// The opponent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opponent: Option<LichessGameEventOpponent>,
    /// Seconds left on the user's clock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds_left: Option<i64>,
    /// The winner's color, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub winner: Option<LichessColor>,
    /// Which APIs can play the game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compat: Option<LichessGameCompat>,
    /// The arena tournament id, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tournament_id: Option<String>,
    /// Any other fields.
    #[serde(flatten)]
    pub other: HashMap<String, Value>,
}

/// An event from the global incoming-event stream. `GET /api/stream/event`
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum LichessIncomingEvent {
    /// A game started.
    #[serde(rename = "gameStart")]
    GameStart {
        /// The started game.
        game: LichessGameEventInfo,
    },
    /// A game finished.
    #[serde(rename = "gameFinish")]
    GameFinish {
        /// The finished game.
        game: LichessGameEventInfo,
    },
    /// A challenge was received or sent.
    #[serde(rename = "challenge")]
    Challenge {
        /// The challenge (boxed: much larger than the other variants).
        challenge: Box<LichessChallenge>,
        /// Which APIs can play the game, if accepted.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        compat: Option<LichessGameCompat>,
    },
    /// A challenge was canceled.
    #[serde(rename = "challengeCanceled")]
    ChallengeCanceled {
        /// The canceled challenge.
        challenge: Box<LichessChallenge>,
    },
    /// A challenge was declined.
    #[serde(rename = "challengeDeclined")]
    ChallengeDeclined {
        /// The declined challenge.
        challenge: Box<LichessChallenge>,
    },
}

#[cfg(test)]
mod incoming_tests {
    use super::*;

    #[test]
    fn parses_game_start_event() {
        let json = r#"{"type":"gameStart","game":{"gameId":"g","color":"white","fen":"x"}}"#;
        let event: LichessIncomingEvent = serde_json::from_str(json).unwrap();
        match event {
            LichessIncomingEvent::GameStart { game } => {
                assert_eq!(game.game_id.as_deref(), Some("g"));
            }
            other => panic!("expected gameStart, got {other:?}"),
        }
    }

    #[test]
    fn parses_challenge_event() {
        let json = r#"{"type":"challenge","challenge":{"id":"c","url":"u","status":"created"}}"#;
        let event: LichessIncomingEvent = serde_json::from_str(json).unwrap();
        assert!(matches!(event, LichessIncomingEvent::Challenge { .. }));
    }
}
