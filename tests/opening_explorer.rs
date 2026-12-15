//! Integration tests for the Opening Explorer API (explorer host routing).

// CLAUDE.md rule 2 scopes the 20-line function cap to src/; integration
// tests sit outside that boundary, so a linear arrange/assert case may
// run long rather than be split for the sake of the count.
#![allow(clippy::too_many_lines)]

use futures_util::StreamExt;
use litchee::LichessClient;
use litchee::api::database::opening_explorer::{LichessExplorerMode, RatingGroup};
use litchee::error::{ApiErrorKind, LichessError};
use litchee::model::{LichessColor, LichessSpeed, LichessVariantKey};
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// Points the *explorer* host at the mock server.
fn client(server: &MockServer) -> LichessClient {
    LichessClient::builder()
        .opening_explorer_url(&server.uri().parse().expect("mock uri is a valid url"))
        .build()
        .expect("client builds")
}

const RESULT: &str = r#"{"opening":{"eco":"B01","name":"Scandinavian"},
    "white":100,"draws":40,"black":60,
    "moves":[{"uci":"e2e4","san":"e4","white":50,"draws":20,"black":30}]}"#;

const HISTORY_RESULT: &str = r#"{"white":100,"draws":40,"black":60,"moves":[],
    "topGames":[],"recentGames":[],
    "history":[{"month":"2015-01","white":3,"draws":1,"black":2},
               {"month":"2015-02","white":7,"draws":2,"black":5}]}"#;

#[tokio::test]
async fn masters_uses_the_explorer_host() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/masters"))
        .and(query_param("fen", "startpos"))
        .respond_with(ResponseTemplate::new(200).set_body_string(RESULT))
        .mount(&server)
        .await;

    let result = client(&server)
        .opening_explorer()
        .masters("startpos")
        .send()
        .await
        .unwrap();

    assert_eq!(result.white, 100);
    assert_eq!(result.moves[0].san, "e4");
}

#[tokio::test]
async fn masters_sends_month_year_bounds_and_counts() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/masters"))
        .and(query_param("since", "1952"))
        .and(query_param("until", "2020-06"))
        .and(query_param("moves", "10"))
        .and(query_param("topGames", "15"))
        .respond_with(ResponseTemplate::new(200).set_body_string(RESULT))
        .mount(&server)
        .await;

    let result = client(&server)
        .opening_explorer()
        .masters("startpos")
        .since("1952")
        .until("2020-06")
        .moves(10)
        .top_games(15)
        .send()
        .await
        .unwrap();

    assert_eq!(result.white, 100);
}

#[tokio::test]
async fn lichess_decodes_game_mode_and_player_title() {
    let server = MockServer::start().await;
    let body = r#"{"white":1,"draws":0,"black":0,"moves":[],
        "topGames":[{"id":"g","uci":"e2e4","winner":"black","mode":"casual",
                     "speed":"rapid","year":2024,"month":"2024-03",
                     "white":{"name":"A","title":"WIM","rating":2300},
                     "black":{"name":"B","rating":2250}}]}"#;
    Mock::given(method("GET"))
        .and(path("/lichess"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let result = client(&server)
        .opening_explorer()
        .lichess("startpos")
        .send()
        .await
        .unwrap();

    let game = &result.top_games[0];
    assert_eq!(game.mode, Some(LichessExplorerMode::Casual));
    assert_eq!(game.speed, Some(LichessSpeed::Rapid));
    assert_eq!(game.month.as_deref(), Some("2024-03"));
    assert_eq!(game.white.as_ref().unwrap().title.as_deref(), Some("WIM"));
}

#[tokio::test]
async fn lichess_sends_play_moves() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/lichess"))
        .and(query_param("play", "e2e4,e7e5"))
        .respond_with(ResponseTemplate::new(200).set_body_string(RESULT))
        .mount(&server)
        .await;

    let result = client(&server)
        .opening_explorer()
        .lichess("startpos")
        .play("e2e4,e7e5")
        .send()
        .await
        .unwrap();

    assert_eq!(result.black, 60);
}

#[tokio::test]
async fn lichess_sends_speeds_and_ratings() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/lichess"))
        .and(query_param("speeds", "blitz,rapid"))
        .and(query_param("ratings", "1600,1800"))
        .respond_with(ResponseTemplate::new(200).set_body_string(RESULT))
        .mount(&server)
        .await;

    let result = client(&server)
        .opening_explorer()
        .lichess("startpos")
        .speeds(&[LichessSpeed::Blitz, LichessSpeed::Rapid])
        .ratings(&[RatingGroup::R1600, RatingGroup::R1800])
        .send()
        .await
        .unwrap();

    assert_eq!(result.black, 60);
}

#[tokio::test]
async fn lichess_sends_variant_dates_and_history() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/lichess"))
        .and(query_param("variant", "crazyhouse"))
        .and(query_param("since", "2015-01"))
        .and(query_param("until", "2020-12"))
        .and(query_param("topGames", "4"))
        .and(query_param("recentGames", "4"))
        .and(query_param("history", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_string(HISTORY_RESULT))
        .mount(&server)
        .await;

    let result = client(&server)
        .opening_explorer()
        .lichess("startpos")
        .variant(LichessVariantKey::Crazyhouse)
        .since("2015-01")
        .until("2020-12")
        .top_games(4)
        .recent_games(4)
        .history(true)
        .send()
        .await
        .unwrap();

    assert_eq!(result.black, 60);
    let history = result.history.expect("history was requested");
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].month, "2015-01");
    assert_eq!(
        (history[1].white, history[1].draws, history[1].black),
        (7, 2, 5)
    );
}

#[tokio::test]
async fn masters_pgn_returns_text() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/masters/pgn/abcd"))
        .respond_with(ResponseTemplate::new(200).set_body_string("[Event \"x\"]\n\n1. e4 *"))
        .mount(&server)
        .await;

    let pgn = client(&server)
        .opening_explorer()
        .masters_pgn("abcd")
        .await
        .unwrap();

    assert!(pgn.contains("1. e4"));
}

#[tokio::test]
async fn player_streams_results() {
    let server = MockServer::start().await;
    let body = concat!(
        r#"{"white":1,"draws":0,"black":0,"moves":[]}"#,
        "\n",
        r#"{"white":2,"draws":1,"black":0,"moves":[]}"#,
        "\n",
    );
    Mock::given(method("GET"))
        .and(path("/player"))
        .and(query_param("player", "bobby"))
        .and(query_param("color", "white"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;
    let stream = client(&server)
        .opening_explorer()
        .player("bobby", LichessColor::White, "startpos")
        .stream()
        .await
        .unwrap();
    let results: Vec<_> = stream.collect().await;
    assert_eq!(results.len(), 2);
}

#[tokio::test]
async fn player_sends_speeds_modes_and_recent_games() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/player"))
        .and(query_param("player", "bobby"))
        .and(query_param("color", "black"))
        .and(query_param("variant", "standard"))
        .and(query_param("speeds", "bullet,blitz"))
        .and(query_param("modes", "rated"))
        .and(query_param("recentGames", "8"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string("{\"white\":1,\"draws\":0,\"black\":0,\"moves\":[]}\n"),
        )
        .mount(&server)
        .await;

    let stream = client(&server)
        .opening_explorer()
        .player("bobby", LichessColor::Black, "startpos")
        .variant(LichessVariantKey::Standard)
        .speeds(&[LichessSpeed::Bullet, LichessSpeed::Blitz])
        .modes(&[LichessExplorerMode::Rated])
        .recent_games(8)
        .stream()
        .await
        .unwrap();

    let results: Vec<_> = stream.collect().await;
    assert_eq!(results.len(), 1);
}

#[tokio::test]
async fn lichess_illegal_move_surfaces_the_plain_text_reason() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/lichess"))
        .respond_with(
            ResponseTemplate::new(400)
                .insert_header("content-type", "text/plain; charset=utf-8")
                .set_body_string("bad request: illegal move e2e5: illegal uci move"),
        )
        .mount(&server)
        .await;

    let error = client(&server)
        .opening_explorer()
        .lichess("startpos")
        .play("e2e5")
        .send()
        .await
        .unwrap_err();

    match error {
        LichessError::Api(api) => {
            assert_eq!(api.kind, ApiErrorKind::BadRequest);
            assert_eq!(
                api.message.as_deref(),
                Some("bad request: illegal move e2e5: illegal uci move")
            );
        }
        other => panic!("expected an API error, got {other:?}"),
    }
}

#[tokio::test]
async fn player_full_indexing_queue_maps_to_a_specific_kind() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/player"))
        .respond_with(
            ResponseTemplate::new(503)
                .insert_header("content-type", "text/plain")
                .set_body_string("indexing queue full"),
        )
        .mount(&server)
        .await;

    let Err(error) = client(&server)
        .opening_explorer()
        .player("thibault", LichessColor::White, "startpos")
        .stream()
        .await
    else {
        panic!("expected the 503 to fail the request");
    };

    match error {
        LichessError::Api(api) => {
            assert_eq!(api.kind, ApiErrorKind::ExplorerIndexingQueueFull);
            assert_eq!(api.message.as_deref(), Some("indexing queue full"));
        }
        other => panic!("expected an API error, got {other:?}"),
    }
}

#[tokio::test]
async fn masters_decodes_game_url_and_pgn_tags() {
    let server = MockServer::start().await;
    let body = r#"{"white":1,"draws":0,"black":0,"moves":[],
        "topGames":[{"id":"g","url":"/import/master/g/white","winner":null,
                     "white":{"name":"Fischer","rating":2785},
                     "black":{"name":"Spassky","rating":2660},"year":1972,
                     "month":"1972-07","event":"World Championship",
                     "site":"Reykjavik","round":"6"}]}"#;
    Mock::given(method("GET"))
        .and(path("/masters"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let result = client(&server)
        .opening_explorer()
        .masters("startpos")
        .send()
        .await
        .unwrap();

    let game = &result.top_games[0];
    assert_eq!(game.url.as_deref(), Some("/import/master/g/white"));
    assert_eq!(game.event.as_deref(), Some("World Championship"));
    assert_eq!(game.site.as_deref(), Some("Reykjavik"));
    assert_eq!(game.round.as_deref(), Some("6"));
}

const BROADCASTS_RESULT: &str = r#"{"opening":null,"white":5,"draws":3,"black":2,
    "moves":[{"uci":"e2e4","san":"e4","white":5,"draws":3,"black":2,
              "averageOpponentRating":2700,"performance":2850,"game":null,
              "opening":null}],
    "topGames":[{"uci":"e2e4","url":"/x","winner":"white","speed":"classical",
                 "white":{"name":"Carlsen","title":"GM","fideId":1503014,"rating":2839},
                 "black":{"name":"Nepo","rating":null},"year":2021,"month":"2021-11",
                 "event":"WCC","site":"Dubai","round":"6","broadcastName":"WCC 2021"}],
    "recentGames":[]}"#;

#[tokio::test]
async fn broadcasts_uses_the_explorer_host_and_decodes_fide_players() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/broadcasts"))
        .and(query_param("fen", "startpos"))
        .respond_with(ResponseTemplate::new(200).set_body_string(BROADCASTS_RESULT))
        .mount(&server)
        .await;

    let result = client(&server)
        .opening_explorer()
        .broadcasts("startpos")
        .send()
        .await
        .unwrap();

    assert_eq!(result.white, 5);
    assert_eq!(result.moves[0].average_opponent_rating, Some(2700));
    assert_eq!(result.moves[0].performance, Some(2850));
    let game = &result.top_games[0];
    assert_eq!(game.url, "/x");
    assert_eq!(game.winner, Some(LichessColor::White));
    assert_eq!(game.speed, Some(LichessSpeed::Classical));
    assert_eq!(game.white.fide_id, Some(1_503_014));
    assert_eq!(game.black.rating, None);
    assert_eq!(game.broadcast_name, "WCC 2021");
}

#[tokio::test]
async fn broadcasts_sends_player_color_and_filters() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/broadcasts"))
        .and(query_param("player", "1503014"))
        .and(query_param("color", "white"))
        .and(query_param("speeds", "classical"))
        .and(query_param("ratings", "2500"))
        .and(query_param("history", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_string(BROADCASTS_RESULT))
        .mount(&server)
        .await;

    let result = client(&server)
        .opening_explorer()
        .broadcasts("startpos")
        .player(1_503_014)
        .color(LichessColor::White)
        .speeds(&[LichessSpeed::Classical])
        .ratings(&[RatingGroup::R2500])
        .history(true)
        .send()
        .await
        .unwrap();

    assert_eq!(result.black, 2);
}

#[tokio::test]
async fn broadcasts_illegal_move_surfaces_the_plain_text_reason() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/broadcasts"))
        .respond_with(
            ResponseTemplate::new(400)
                .insert_header("content-type", "text/plain; charset=utf-8")
                .set_body_string("bad request: illegal move e2e5: illegal uci move"),
        )
        .mount(&server)
        .await;

    let error = client(&server)
        .opening_explorer()
        .broadcasts("startpos")
        .play("e2e5")
        .send()
        .await
        .unwrap_err();

    match error {
        LichessError::Api(api) => {
            assert_eq!(api.kind, ApiErrorKind::BadRequest);
            assert_eq!(
                api.message.as_deref(),
                Some("bad request: illegal move e2e5: illegal uci move")
            );
        }
        other => panic!("expected an API error, got {other:?}"),
    }
}

/// Decodes Lichess's own documented `/broadcasts` example (vendored from the
/// spec's `examples/openingExplorer-broadcasts.json.yaml`), so the DTOs are
/// checked against an authored payload: a named opening, a `null` move game,
/// players without a title, games without a speed, and a `null` rating.
#[tokio::test]
async fn broadcasts_decodes_spec_example() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/broadcasts"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(include_str!("fixtures/opening_explorer_broadcasts.json")),
        )
        .mount(&server)
        .await;

    let result = client(&server)
        .opening_explorer()
        .broadcasts("startpos")
        .send()
        .await
        .unwrap();

    let opening = result
        .opening
        .as_ref()
        .expect("the example names its opening");
    assert_eq!(
        (opening.eco.as_str(), opening.name.as_str()),
        ("A45", "Indian Defense")
    );
    assert_eq!((result.white, result.draws, result.black), (1, 2, 3));
    assert_eq!(result.moves.len(), 2);
    assert_eq!(result.moves[0].average_rating, Some(2098));
    assert!(result.moves[0].game.is_none());
    let move_game = result.moves[1]
        .game
        .as_ref()
        .expect("second move has a game");
    assert_eq!(move_game.uci, None);
    assert_eq!(move_game.white.fide_id, Some(1_133_837));
    assert_eq!(move_game.round.as_deref(), Some("9.16"));
    assert_eq!(result.top_games.len(), 4);
    let top = &result.top_games[0];
    assert_eq!(top.uci.as_deref(), Some("g5h4"));
    assert_eq!(top.speed, Some(LichessSpeed::Classical));
    assert_eq!(top.white.title.as_deref(), Some("GM"));
    assert_eq!(top.month.as_deref(), Some("2026-09"));
    assert_eq!(
        top.event.as_deref(),
        Some("1st Berjaya Global Chess Open 2026 - Masters")
    );
    assert_eq!(result.top_games[2].speed, None);
    let recent = &result.recent_games[0];
    assert_eq!(recent.winner, Some(LichessColor::Black));
    assert_eq!(recent.white.rating, None);
    assert_eq!(recent.white.fide_id, Some(144_468_822));
    assert!(recent.broadcast_name.starts_with("Juegos Universitarios"));
    assert_eq!(result.history, None);
}
