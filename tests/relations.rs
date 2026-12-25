//! Integration tests for the Relations API.

// CLAUDE.md rule 2 scopes the 20-line function cap to src/; integration
// tests sit outside that boundary, so a linear arrange/assert case may
// run long rather than be split for the sake of the count.
#![allow(clippy::too_many_lines)]

use futures_util::StreamExt;
use litchee::LichessClient;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(server: &MockServer) -> LichessClient {
    LichessClient::builder()
        .base_url(&server.uri().parse().expect("mock uri is a valid url"))
        .token("test-token")
        .build()
        .expect("client builds")
}

#[tokio::test]
async fn following_streams_ndjson_users() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/rel/following"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string(include_str!("fixtures/following.ndjson")),
        )
        .mount(&server)
        .await;
    let stream = client(&server).relations().following().await.unwrap();
    let users: Vec<_> = stream.collect().await;
    let first = users[0].as_ref().unwrap();
    assert_eq!(first.user.id, "akeem");
    assert_ne!(first.url, "");
}

#[tokio::test]
async fn follow_posts_to_the_user_path() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/rel/follow/bobby"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok":true}"#))
        .mount(&server)
        .await;

    client(&server).relations().follow("bobby").await.unwrap();
}

#[tokio::test]
async fn unfollow_posts_to_the_user_path() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/rel/unfollow/bobby"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok":true}"#))
        .mount(&server)
        .await;

    client(&server).relations().unfollow("bobby").await.unwrap();
}

#[tokio::test]
async fn block_posts_to_the_user_path() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/rel/block/bobby"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok":true}"#))
        .mount(&server)
        .await;

    client(&server).relations().block("bobby").await.unwrap();
}

#[tokio::test]
async fn unblock_posts_to_the_user_path() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/rel/unblock/bobby"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok":true}"#))
        .mount(&server)
        .await;

    client(&server).relations().unblock("bobby").await.unwrap();
}
