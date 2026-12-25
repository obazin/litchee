//! Integration tests for the Puzzles API.

// CLAUDE.md rule 2 scopes the 20-line function cap to src/; integration
// tests sit outside that boundary, so a linear arrange/assert case may
// run long rather than be split for the sake of the count.
#![allow(clippy::too_many_lines)]

use futures_util::StreamExt;
use litchee::LichessClient;
use litchee::api::training::puzzles::PuzzleDifficulty;
use litchee::model::LichessColor;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(server: &MockServer) -> LichessClient {
    LichessClient::builder()
        .base_url(&server.uri().parse().expect("mock uri is a valid url"))
        .token("test-token")
        .build()
        .expect("client builds")
}

const PUZZLE: &str = r#"{"game":{"id":"g",
    "players":[{"color":"white","id":"a","name":"A","rating":1500},
               {"color":"black","id":"b","name":"B","rating":1490}]},
    "puzzle":{"id":"p","initialPly":20,"plays":100,"rating":1600,
              "solution":["e2e4"],"themes":["mateIn1"]}}"#;

#[tokio::test]
async fn daily_returns_puzzle_and_game() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/puzzle/daily"))
        .respond_with(ResponseTemplate::new(200).set_body_string(PUZZLE))
        .mount(&server)
        .await;

    let pg = client(&server).puzzles().daily().await.unwrap();

    assert_eq!(pg.puzzle.id, "p");
}

#[tokio::test]
async fn get_fetches_a_puzzle_by_id() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/puzzle/p"))
        .respond_with(ResponseTemplate::new(200).set_body_string(PUZZLE))
        .mount(&server)
        .await;

    let pg = client(&server).puzzles().get("p").await.unwrap();

    assert_eq!(pg.puzzle.rating, Some(1600));
}

#[tokio::test]
async fn next_sends_angle_and_difficulty() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/puzzle/next"))
        .and(query_param("angle", "mateIn2"))
        .and(query_param("difficulty", "harder"))
        .respond_with(ResponseTemplate::new(200).set_body_string(PUZZLE))
        .mount(&server)
        .await;

    let pg = client(&server)
        .puzzles()
        .next(Some("mateIn2"), Some(PuzzleDifficulty::Harder), None)
        .await
        .unwrap();

    assert_eq!(pg.puzzle.id, "p");
}

#[tokio::test]
async fn activity_streams_rounds() {
    let server = MockServer::start().await;
    let body = concat!(
        r#"{"date":1,"win":true,"puzzle":{"id":"p1","fen":"x","lastMove":"a1a2","plays":1,"rating":1500,"solution":["a1a2"],"themes":["t"]}}"#,
        "\n",
        r#"{"date":2,"win":false,"puzzle":{"id":"p2","fen":"y","lastMove":"b1b2","plays":2,"rating":1510,"solution":["b1b2"],"themes":["t"]}}"#,
        "\n",
    );
    Mock::given(method("GET"))
        .and(path("/api/puzzle/activity"))
        .and(query_param("max", "2"))
        .and(query_param("since", "1700000000000"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let stream = client(&server)
        .puzzles()
        .activity(Some(2), None, Some(1_700_000_000_000))
        .await
        .unwrap();
    let rounds: Vec<_> = stream.collect().await;

    assert_eq!(rounds.len(), 2);
    assert!(rounds[0].as_ref().unwrap().win);
}

#[tokio::test]
async fn batch_returns_puzzles() {
    let server = MockServer::start().await;
    let body = format!(r#"{{"puzzles":[{PUZZLE}]}}"#);
    Mock::given(method("GET"))
        .and(path("/api/puzzle/batch/mix"))
        .and(query_param("nb", "5"))
        .and(query_param("difficulty", "hardest"))
        .and(query_param("color", "white"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;
    let batch = client(&server)
        .puzzles()
        .batch(
            "mix",
            5,
            Some(PuzzleDifficulty::Hardest),
            Some(LichessColor::White),
        )
        .await
        .unwrap();
    assert_eq!(batch.puzzles.len(), 1);
}

#[tokio::test]
async fn racer_get_and_create() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/racer/r1"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string(include_str!("fixtures/puzzle_race.json")),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/racer"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"id":"r2","url":"u2"}"#))
        .mount(&server)
        .await;
    let results = client(&server).puzzles().racer("r1").await.unwrap();
    assert_eq!(results.id, "nkEw7");
    assert_eq!(results.players[0].score, 62);
    assert_eq!(
        client(&server).puzzles().create_racer().await.unwrap().id,
        "r2"
    );
}

#[tokio::test]
async fn dashboard_and_storm() {
    use litchee::api::training::puzzles::LichessPuzzleSolution;
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/puzzle/dashboard/30"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(include_str!("fixtures/puzzle_dashboard.json")),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/puzzle/batch/mix"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"puzzles":[]}"#))
        .mount(&server)
        .await;
    let dash = client(&server).puzzles().dashboard(30).await.unwrap();
    assert_eq!((dash.days, dash.global.nb), (30, 2184));
    assert_eq!(dash.themes["middlegame"].results.first_wins, 637);
    let sols = [LichessPuzzleSolution::new("p1", true)];
    let batch = client(&server)
        .puzzles()
        .solve_batch("mix", &sols, 0)
        .await
        .unwrap();
    assert_eq!(batch.puzzles, []);
}

#[tokio::test]
async fn solve_batch_sends_nb_and_decodes_rounds() {
    use litchee::api::training::puzzles::LichessPuzzleSolution;
    let server = MockServer::start().await;
    let body = format!(
        r#"{{"puzzles":[{PUZZLE}],
             "rounds":[{{"id":"p1","win":true,"ratingDiff":7}}]}}"#
    );
    Mock::given(method("POST"))
        .and(path("/api/puzzle/batch/mix"))
        .and(query_param("nb", "3"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let solutions = [LichessPuzzleSolution::new("p1", true)];
    let response = client(&server)
        .puzzles()
        .solve_batch("mix", &solutions, 3)
        .await
        .unwrap();

    assert_eq!(response.puzzles.len(), 1);
    assert_eq!(response.rounds.len(), 1);
    assert_eq!(response.rounds[0].rating_diff, Some(7));
}

#[tokio::test]
async fn replay_returns_session() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/puzzle/replay/30/mateIn1"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string(include_str!("fixtures/puzzle_replay.json")),
        )
        .mount(&server)
        .await;

    let replay = client(&server)
        .puzzles()
        .replay(30, "mateIn1")
        .await
        .unwrap();

    assert_eq!((replay.replay.days, replay.replay.nb), (90, 1092));
    assert_ne!(replay.angle.name, "");
}

#[tokio::test]
async fn storm_dashboard_returns_scores() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/storm/dashboard/maia"))
        .and(query_param("days", "30"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string(include_str!("fixtures/puzzle_storm.json")),
        )
        .mount(&server)
        .await;

    let dash = client(&server)
        .puzzles()
        .storm_dashboard("maia", Some(30))
        .await
        .unwrap();

    assert_eq!(dash.high.all_time, 33);
    assert_eq!(dash.days[0].id, "2025/2/8");
}
