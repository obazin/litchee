//! The Messaging API: send private messages.
//!
//! Reached through [`LichessClient::messaging`].

use reqwest::Method;
use serde::Serialize;

use crate::client::LichessClient;
use crate::config::Host;
use crate::error::Result;
use crate::http;

/// Form body for sending a private message.
#[derive(Debug, Serialize)]
struct SendMessageForm<'a> {
    text: &'a str,
    #[serde(rename = "destToken", skip_serializing_if = "Option::is_none")]
    dest_token: Option<&'a str>,
}

/// Accessor for the Messaging API.
#[derive(Debug)]
pub struct MessagingApi<'a> {
    client: &'a LichessClient,
}

impl<'a> MessagingApi<'a> {
    /// Binds the accessor to a client.
    pub(crate) fn new(client: &'a LichessClient) -> Self {
        Self { client }
    }

    /// Sends a private message to another player.
    ///
    /// `dest_token` is an optional OAuth token of the recipient; it proves a
    /// relationship with them and increases the chances of delivery. Pass
    /// `None` to omit it.
    ///
    /// Requires the `msg:write` scope. `POST /inbox/{username}`
    pub async fn send(&self, username: &str, text: &str, dest_token: Option<&str>) -> Result<()> {
        let path = format!("/inbox/{}", http::segment(username));
        let form = SendMessageForm { text, dest_token };
        let request = self
            .client
            .request(Method::POST, Host::Default, &path)
            .form(&form);
        http::ok(request).await
    }
}

impl LichessClient {
    /// Messaging API: send private messages to other players.
    #[must_use]
    pub fn messaging(&self) -> MessagingApi<'_> {
        MessagingApi::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_message_without_dest_token() {
        let form = SendMessageForm {
            text: "Thank you for the game!",
            dest_token: None,
        };
        let body = serde_urlencoded::to_string(&form).unwrap();
        assert_eq!(body, "text=Thank+you+for+the+game%21");
        // The optional token must not be serialized when omitted.
        assert!(!body.contains("destToken"));
    }

    #[test]
    fn serializes_message_with_dest_token() {
        let form = SendMessageForm {
            text: "hi",
            dest_token: Some("lip_token"),
        };
        let body = serde_urlencoded::to_string(&form).unwrap();
        assert!(body.contains("text=hi"));
        assert!(body.contains("destToken=lip_token"));
    }
}
