//! Integration tests for the Games API.

// CLAUDE.md rule 2 scopes the 20-line function cap to src/; integration
// tests sit outside that boundary, so a linear arrange/assert case may
// run long rather than be split for the sake of the count.
#![allow(clippy::too_many_lines)]

use futures_util::StreamExt;
use litchee::LichessClient;
use litchee::api::gameplay::games::{GameSort, LichessGameStatusName};
use litchee::model::{GameExportOptions, LichessColor, LichessVariantKey};
use wiremock::matchers::{
    body_string_contains, header, method, path, query_param, query_param_is_missing,
};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(server: &MockServer) -> LichessClient {
    LichessClient::builder()
        .base_url(&server.uri().parse().expect("mock uri is a valid url"))
        .token("test-token")
        .build()
        .expect("client builds")
}

#[tokio::test]
async fn export_single_game_as_json() {
    let server = MockServer::start().await;
    let body = r#"{"id":"q7ZvsdUF","rated":true,"winner":"white","status":"mate"}"#;
    Mock::given(method("GET"))
        .and(path("/game/export/q7ZvsdUF"))
        .and(header("accept", "application/json"))
        .and(query_param("evals", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let game = client(&server)
        .games()
        .export("q7ZvsdUF")
        .export(GameExportOptions::default().evals(true))
        .json()
        .await
        .unwrap();

    assert_eq!(game.id, "q7ZvsdUF");
    assert_eq!(game.winner, Some(LichessColor::White));
}

#[tokio::test]
async fn export_single_game_as_pgn_sets_accept_header() {
    let server = MockServer::start().await;
    let pgn = "[Event \"Casual\"]\n\n1. e4 e5 *";
    Mock::given(method("GET"))
        .and(path("/game/export/abcd1234"))
        .and(header("accept", "application/x-chess-pgn"))
        .respond_with(ResponseTemplate::new(200).set_body_string(pgn))
        .mount(&server)
        .await;

    let exported = client(&server)
        .games()
        .export("abcd1234")
        .pgn()
        .await
        .unwrap();

    assert!(exported.contains("1. e4 e5"));
}

#[tokio::test]
async fn export_user_games_streams_ndjson() {
    let server = MockServer::start().await;
    let body = "{\"id\":\"g1\"}\n{\"id\":\"g2\"}\n";
    Mock::given(method("GET"))
        .and(path("/api/games/user/bobby"))
        .and(query_param("max", "2"))
        .and(header("accept", "application/x-ndjson"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let stream = client(&server)
        .games()
        .export_user("bobby")
        .max(2)
        .rated(true)
        .stream()
        .await
        .unwrap();
    let games: Vec<_> = stream.collect().await;

    assert_eq!(games.len(), 2);
    assert_eq!(games[1].as_ref().unwrap().id, "g2");
}

#[tokio::test]
async fn import_game_posts_pgn() {
    let server = MockServer::start().await;
    let body = r#"{"id":"abcd1234","url":"https://lichess.org/abcd1234"}"#;
    Mock::given(method("POST"))
        .and(path("/api/import"))
        .and(body_string_contains("pgn="))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let imported = client(&server)
        .games()
        .import_game("1. e4 e5 *")
        .await
        .unwrap();

    assert_eq!(imported.id, "abcd1234");
}

#[tokio::test]
async fn now_playing_returns_games() {
    let server = MockServer::start().await;
    let body = r#"{"nbMyTurn":1,"nowPlaying":[
        {"gameId":"g","fullId":"gf","color":"white","fen":"x","rating":1600,
         "status":{"id":20,"name":"started"},
         "variant":{"key":"chess960","name":"Chess960","short":"960"},
         "opponent":{"id":"o","username":"O","rating":1500}},
        {"gameId":"h","fullId":"hf","color":"black","fen":"y",
         "status":{"id":20,"name":"started"},
         "opponent":{"id":null,"username":"Stockfish level 3","ai":3}}]}"#;
    Mock::given(method("GET"))
        .and(path("/api/account/playing"))
        .and(query_param("nb", "10"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;
    let playing = client(&server).games().now_playing(Some(10)).await.unwrap();
    assert_eq!(playing.nb_my_turn, 1);
    let human = &playing.now_playing[0];
    assert_eq!(human.game_id, "g");
    assert_eq!(human.rating, Some(1600));
    assert_eq!(human.opponent.id.as_deref(), Some("o"));
    assert_eq!(human.opponent.username, "O");
    assert_eq!(human.status.as_ref().unwrap().id, 20);
    let variant = human.variant.as_ref().unwrap();
    assert_eq!(variant.key, Some(LichessVariantKey::Chess960));
    assert_eq!(variant.short.as_deref(), Some("960"));
    let ai = &playing.now_playing[1];
    assert_eq!(ai.opponent.id, None);
    assert_eq!(ai.opponent.ai, Some(3));
}

#[tokio::test]
async fn chat_returns_messages() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/game/g/chat"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(r#"{"lines":[{"user":"Toby","text":"hi"}]}"#),
        )
        .mount(&server)
        .await;
    let chat = client(&server).games().chat("g").await.unwrap();
    assert_eq!(chat[0].user, "Toby");
}

#[tokio::test]
async fn export_by_ids_streams_games() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/games/export/_ids"))
        .and(body_string_contains("a,b"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string("{\"id\":\"a\"}\n{\"id\":\"b\"}\n"),
        )
        .mount(&server)
        .await;
    let stream = client(&server)
        .games()
        .export_by_ids(&["a", "b"])
        .stream()
        .await
        .unwrap();
    let games: Vec<_> = stream.collect().await;
    assert_eq!(games.len(), 2);
}

#[tokio::test]
async fn stream_moves_yields_updates() {
    let server = MockServer::start().await;
    let body = "{\"fen\":\"x\",\"lastMove\":\"e2e4\"}\n{\"fen\":\"y\",\"lm\":\"e7e5\",\"wc\":100,\"bc\":99}\n";
    Mock::given(method("GET"))
        .and(path("/api/stream/game/g"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;
    let stream = client(&server).games().stream_moves("g").await.unwrap();
    let updates: Vec<_> = stream.collect().await;
    assert_eq!(updates.len(), 2);
    assert_eq!(updates[1].as_ref().unwrap().lm.as_deref(), Some("e7e5"));
}

#[tokio::test]
async fn current_game_returns_game() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/user/bobby/current-game"))
        .and(header("accept", "application/json"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"id":"cur123"}"#))
        .mount(&server)
        .await;
    let game = client(&server)
        .games()
        .current_game("bobby")
        .json()
        .await
        .unwrap();
    assert_eq!(game.id, "cur123");
}

#[tokio::test]
async fn export_user_games_as_pgn_sets_accept_header() {
    let server = MockServer::start().await;
    let pgn = "[Event \"Rated\"]\n\n1. d4 d5 *";
    Mock::given(method("GET"))
        .and(path("/api/games/user/bobby"))
        .and(header("accept", "application/x-chess-pgn"))
        .respond_with(ResponseTemplate::new(200).set_body_string(pgn))
        .mount(&server)
        .await;
    let exported = client(&server)
        .games()
        .export_user("bobby")
        .pgn()
        .await
        .unwrap();
    assert!(exported.contains("1. d4 d5"));
}

#[tokio::test]
async fn export_bookmarks_streams_games() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/games/export/bookmarks"))
        .and(header("accept", "application/x-ndjson"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string("{\"id\":\"b1\"}\n{\"id\":\"b2\"}\n"),
        )
        .mount(&server)
        .await;
    let stream = client(&server)
        .games()
        .export_bookmarks()
        .stream()
        .await
        .unwrap();
    let games: Vec<_> = stream.collect().await;
    assert_eq!(games.len(), 2);
    assert_eq!(games[0].as_ref().unwrap().id, "b1");
}

#[tokio::test]
async fn export_imports_streams_games() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/games/export/imports"))
        .and(header("accept", "application/x-ndjson"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{\"id\":\"i1\"}\n"))
        .mount(&server)
        .await;
    let stream = client(&server).games().export_imports().await.unwrap();
    let games: Vec<_> = stream.collect().await;
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].as_ref().unwrap().id, "i1");
}

#[tokio::test]
async fn stream_by_users_streams_games() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/stream/games-by-users"))
        .and(query_param("withCurrentGames", "true"))
        .and(body_string_contains("alice,bob"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(include_str!("fixtures/games_streamed_by_users.ndjson")),
        )
        .mount(&server)
        .await;
    let stream = client(&server)
        .games()
        .stream_by_users(&["alice", "bob"], Some(true))
        .await
        .unwrap();
    let games: Vec<_> = stream.collect().await;
    let first = games[0].as_ref().unwrap();
    assert_eq!(first.id, "KtXOM3E2");
    assert_eq!(first.status_name, Some(LichessGameStatusName::Started));
}

#[tokio::test]
async fn stream_by_ids_streams_games() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/stream/games/mystream"))
        .and(body_string_contains("a,b"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(include_str!("fixtures/games_streamed_by_ids.ndjson")),
        )
        .mount(&server)
        .await;
    let stream = client(&server)
        .games()
        .stream_by_ids("mystream", &["a", "b"])
        .await
        .unwrap();
    let games: Vec<_> = stream.collect().await;
    let first = games[0].as_ref().unwrap();
    assert_eq!(first.id, "KtXOM3E2");
    assert_eq!(first.status_name, Some(LichessGameStatusName::Started));
}

#[tokio::test]
async fn export_user_games_sends_export_block_and_filters() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/games/user/bobby"))
        .and(query_param("vs", "magnus"))
        .and(query_param("analysed", "true"))
        .and(query_param("finished", "false"))
        .and(query_param("lastFen", "true"))
        .and(query_param("withBookmarked", "true"))
        .and(query_param("sort", "dateAsc"))
        .and(query_param("clocks", "true"))
        .and(query_param("accuracy", "true"))
        .and(query_param("division", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{\"id\":\"g1\"}\n"))
        .mount(&server)
        .await;

    let stream = client(&server)
        .games()
        .export_user("bobby")
        .vs("magnus")
        .analysed(true)
        .finished(false)
        .last_fen(true)
        .with_bookmarked(true)
        .sort(GameSort::DateAsc)
        .export(
            GameExportOptions::default()
                .clocks(true)
                .accuracy(true)
                .division(true),
        )
        .stream()
        .await
        .unwrap();
    let games: Vec<_> = stream.collect().await;
    assert_eq!(games.len(), 1);
}

#[tokio::test]
async fn export_by_ids_sends_export_options() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/games/export/_ids"))
        .and(query_param("clocks", "true"))
        .and(query_param("literate", "true"))
        .and(body_string_contains("a,b"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{\"id\":\"a\"}\n"))
        .mount(&server)
        .await;

    let stream = client(&server)
        .games()
        .export_by_ids(&["a", "b"])
        .export(GameExportOptions::default().clocks(true).literate(true))
        .stream()
        .await
        .unwrap();
    let games: Vec<_> = stream.collect().await;
    assert_eq!(games.len(), 1);
}

#[tokio::test]
async fn export_bookmarks_sends_filters_and_export() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/games/export/bookmarks"))
        .and(query_param("max", "5"))
        .and(query_param("sort", "dateAsc"))
        .and(query_param("moves", "false"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{\"id\":\"b1\"}\n"))
        .mount(&server)
        .await;

    let stream = client(&server)
        .games()
        .export_bookmarks()
        .max(5)
        .sort(GameSort::DateAsc)
        .export(GameExportOptions::default().moves(false))
        .stream()
        .await
        .unwrap();
    let games: Vec<_> = stream.collect().await;
    assert_eq!(games.len(), 1);
}

#[tokio::test]
async fn export_by_ids_pgn_sets_accept_header() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/games/export/_ids"))
        .and(header("accept", "application/x-chess-pgn"))
        .and(body_string_contains("a,b"))
        .respond_with(ResponseTemplate::new(200).set_body_string("[Event \"x\"]\n\n1. e4 *"))
        .mount(&server)
        .await;

    let pgn = client(&server)
        .games()
        .export_by_ids(&["a", "b"])
        .pgn()
        .await
        .unwrap();
    assert!(pgn.contains("1. e4"));
}

#[tokio::test]
async fn export_bookmarks_pgn_sets_accept_header() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/games/export/bookmarks"))
        .and(header("accept", "application/x-chess-pgn"))
        .respond_with(ResponseTemplate::new(200).set_body_string("[Event \"x\"]\n\n1. d4 *"))
        .mount(&server)
        .await;

    let pgn = client(&server)
        .games()
        .export_bookmarks()
        .pgn()
        .await
        .unwrap();
    assert!(pgn.contains("1. d4"));
}

#[tokio::test]
async fn current_game_pgn_sets_accept_and_export() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/user/bobby/current-game"))
        .and(header("accept", "application/x-chess-pgn"))
        .and(query_param("clocks", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_string("[Event \"x\"]\n\n1. e4 *"))
        .mount(&server)
        .await;

    let pgn = client(&server)
        .games()
        .current_game("bobby")
        .export(GameExportOptions::default().clocks(true))
        .pgn()
        .await
        .unwrap();
    assert!(pgn.contains("1. e4"));
}

#[tokio::test]
async fn add_to_stream_posts_ids() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/stream/games/mystream/add"))
        .and(body_string_contains("a,b"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok":true}"#))
        .mount(&server)
        .await;
    client(&server)
        .games()
        .add_to_stream("mystream", &["a", "b"])
        .await
        .unwrap();
}

#[tokio::test]
async fn bookmark_toggles_game() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/bookmark/5IrD6Gzz"))
        .and(query_param_is_missing("v"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    client(&server)
        .games()
        .bookmark("5IrD6Gzz", None)
        .await
        .unwrap();
}

#[tokio::test]
async fn bookmark_sets_explicit_value() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/bookmark/5IrD6Gzz"))
        .and(query_param("v", "true"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    client(&server)
        .games()
        .bookmark("5IrD6Gzz", Some(true))
        .await
        .unwrap();
}
