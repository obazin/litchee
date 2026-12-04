//! Deserialization tests against Lichess's own example payloads.
//!
//! The JSON fixtures under `tests/fixtures/` are vendored (and converted to
//! strict JSON) from the official `OpenAPI` spec's `examples/` directory. Decoding
//! them through the real client path guards against DTO drift: if our `Lichess*`
//! types stop matching the shapes the API documents, these fail. They use
//! Lichess-authored payloads rather than hand-written minimal mocks.

// CLAUDE.md rule 2 scopes the 20-line function cap to src/; integration
// tests sit outside that boundary, so a linear arrange/assert case may
// run long rather than be split for the sake of the count.
#![allow(clippy::too_many_lines)]

use litchee::LichessClient;
use litchee::api::users::players::UserQuery;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(server: &MockServer) -> LichessClient {
    LichessClient::builder()
        .base_url(&server.uri().parse().expect("mock uri is a valid url"))
        .token("test-token")
        .build()
        .expect("client builds")
}

async fn serve(server: &MockServer, route: &str, body: &str) {
    Mock::given(method("GET"))
        .and(path(route))
        .respond_with(ResponseTemplate::new(200).set_body_string(body.to_owned()))
        .mount(server)
        .await;
}

#[tokio::test]
async fn account_profile_decodes_spec_example() {
    let server = MockServer::start().await;
    serve(
        &server,
        "/api/account",
        include_str!("fixtures/account_profile.json"),
    )
    .await;
    let me = client(&server).account().profile().await.unwrap();
    // Assert nested fields too, so a DTO that drops/renames one is caught
    // (serde ignores unknown fields, so a bare id check would not notice).
    assert_ne!(me.user.id, "");
    assert_ne!(me.url, "");
    assert!(me.user.perfs.is_some(), "perfs should decode");
    assert!(me.count.is_some(), "count should decode");
}

#[tokio::test]
async fn user_public_data_decodes_spec_example() {
    let server = MockServer::start().await;
    serve(
        &server,
        "/api/user/anyone",
        include_str!("fixtures/user_public.json"),
    )
    .await;
    let user = client(&server)
        .users()
        .get("anyone", &UserQuery::default())
        .await
        .unwrap();
    assert_ne!(user.user.id, "");
    assert_ne!(user.user.username, "");
    assert!(user.user.perfs.is_some(), "perfs should decode");
}

#[tokio::test]
async fn game_decodes_spec_example() {
    let server = MockServer::start().await;
    serve(
        &server,
        "/api/user/anyone/current-game",
        include_str!("fixtures/game_export.json"),
    )
    .await;
    let game = client(&server)
        .games()
        .current_game("anyone")
        .json()
        .await
        .unwrap();
    assert_ne!(game.id, "");
    assert!(game.moves.is_some(), "moves should decode");
    assert!(game.status.is_some(), "status should decode");
    // `players.white`/`black` are non-optional, so this also exercises their decode.
    assert!(game.players.is_some(), "players should decode");
}

#[tokio::test]
async fn team_decodes_spec_example() {
    let server = MockServer::start().await;
    serve(
        &server,
        "/api/team/anyteam",
        include_str!("fixtures/team_single.json"),
    )
    .await;
    let team = client(&server).teams().get("anyteam").await.unwrap();
    assert_ne!(team.id, "");
    assert_ne!(team.name, "");
    assert!(team.leader.is_some(), "leader should decode");
}

#[tokio::test]
async fn team_updates_decodes_spec_example() {
    let server = MockServer::start().await;
    serve(
        &server,
        "/team/updates",
        include_str!("fixtures/team_updates.json"),
    )
    .await;
    let updates = client(&server).teams().updates(1).await.unwrap();
    assert_eq!(updates.updates.nb_results, 46);
    assert_eq!(updates.updates.current_page_results.len(), 2);
    assert_eq!(updates.by_team.len(), 2);
    assert_eq!(updates.by_team[1].unread, 6);
    let message = &updates.updates.current_page_results[0].msg;
    assert_eq!(message.sender.id, "thibault");
    assert!(message.team.is_some(), "update team should decode");
}

#[tokio::test]
async fn team_updates_of_team_decodes_spec_example() {
    let server = MockServer::start().await;
    serve(
        &server,
        "/team/updates/lichess-chess960",
        include_str!("fixtures/team_updates_of_team.json"),
    )
    .await;
    let updates = client(&server)
        .teams()
        .team_updates("lichess-chess960", 1)
        .await
        .unwrap();
    assert_eq!(updates.team.id, "lichess-chess960");
    assert!(updates.subscribed);
    assert_eq!(updates.updates.current_page_results.len(), 1);
}

#[tokio::test]
async fn server_version_decodes_spec_example() {
    let server = MockServer::start().await;
    serve(
        &server,
        "/api/version",
        include_str!("fixtures/server_version.json"),
    )
    .await;
    let version = client(&server).server().version().await.unwrap();
    assert!(!version.server.date.is_empty(), "date should decode");
    assert!(!version.server.commit.is_empty(), "commit should decode");
}

#[tokio::test]
async fn puzzle_decodes_spec_example() {
    let server = MockServer::start().await;
    serve(
        &server,
        "/api/puzzle/anypuzzle",
        include_str!("fixtures/puzzle_by_id.json"),
    )
    .await;
    let puzzle = client(&server).puzzles().get("anypuzzle").await.unwrap();
    // Exercise both nested objects, not just non-panic.
    assert!(!puzzle.puzzle.id.is_empty(), "puzzle.id should decode");
    assert!(!puzzle.game.id.is_empty(), "game.id should decode");
}
