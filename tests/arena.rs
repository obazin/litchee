//! Integration tests for the Arena Tournaments API.

// CLAUDE.md rule 2 scopes the 20-line function cap to src/; integration
// tests sit outside that boundary, so a linear arrange/assert case may
// run long rather than be split for the sake of the count.
#![allow(clippy::too_many_lines)]

use futures_util::StreamExt;
use litchee::LichessClient;
use litchee::api::tournaments::arena::ArenaConditions;
use litchee::model::{GameExportOptions, LichessTournamentStatus};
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
async fn list_returns_grouped_tournaments() {
    let server = MockServer::start().await;
    let body = r#"{"created":[],"started":[{"id":"abc","fullName":"Hourly","nbPlayers":50}],
        "finished":[]}"#;
    Mock::given(method("GET"))
        .and(path("/api/tournament"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let list = client(&server).arena().list().await.unwrap();

    assert_eq!(list.started[0].id, "abc");
}

#[tokio::test]
async fn create_posts_clock_and_name() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/tournament"))
        .and(body_string_contains("name=Blitz"))
        .and(body_string_contains("clockTime=3"))
        .and(body_string_contains("clockIncrement=0"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"id":"new1"}"#))
        .mount(&server)
        .await;

    let arena = client(&server)
        .arena()
        .create("Blitz", 3.0, 0, 60)
        .rated(true)
        .send()
        .await
        .unwrap();

    assert_eq!(arena.id, "new1");
}

#[tokio::test]
async fn create_posts_conditions_and_extra_fields() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/tournament"))
        .and(body_string_contains("berserkable=false"))
        .and(body_string_contains("password=secret"))
        .and(body_string_contains("teamBattleByTeam=coders"))
        .and(body_string_contains("conditions.minRating.rating=1600"))
        .and(body_string_contains("conditions.nbRatedGame.nb=20"))
        .and(body_string_contains("conditions.bots=false"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"id":"new2"}"#))
        .mount(&server)
        .await;

    let arena = client(&server)
        .arena()
        .create("Team", 3.0, 0, 60)
        .berserkable(false)
        .password("secret")
        .team_battle_by_team("coders")
        .conditions(
            ArenaConditions::default()
                .min_rating(1600)
                .nb_rated_games(20)
                .bots(false),
        )
        .send()
        .await
        .unwrap();

    assert_eq!(arena.id, "new2");
}

#[tokio::test]
async fn join_posts_to_the_join_path() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/tournament/abc/join"))
        .and(body_string_contains("password=code"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok":true}"#))
        .mount(&server)
        .await;

    client(&server)
        .arena()
        .join("abc", Some("code"), None, None)
        .await
        .unwrap();
}

#[tokio::test]
async fn results_streams_rows() {
    let server = MockServer::start().await;
    let body = concat!(
        r#"{"rank":1,"score":20,"username":"A","rating":2400}"#,
        "\n",
        r#"{"rank":2,"score":18,"username":"B","rating":2350}"#,
        "\n",
    );
    Mock::given(method("GET"))
        .and(path("/api/tournament/abc/results"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let stream = client(&server)
        .arena()
        .results("abc", None, None)
        .await
        .unwrap();
    let results: Vec<_> = stream.collect().await;

    assert_eq!(results.len(), 2);
    assert_eq!(results[0].as_ref().unwrap().username, "A");
}

#[tokio::test]
async fn results_sends_nb_and_sheet() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/tournament/abc/results"))
        .and(query_param("nb", "10"))
        .and(query_param("sheet", "true"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string("{\"rank\":1,\"score\":20,\"username\":\"A\",\"rating\":2400}\n"),
        )
        .mount(&server)
        .await;

    let stream = client(&server)
        .arena()
        .results("abc", Some(10), Some(true))
        .await
        .unwrap();
    let results: Vec<_> = stream.collect().await;
    assert_eq!(results.len(), 1);
}

#[tokio::test]
async fn games_streams_with_ndjson_accept() {
    let server = MockServer::start().await;
    let body = "{\"id\":\"g1\"}\n{\"id\":\"g2\"}\n";
    Mock::given(method("GET"))
        .and(path("/api/tournament/abc/games"))
        .and(header("accept", "application/x-ndjson"))
        .and(query_param_is_missing("player"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let stream = client(&server).arena().games("abc").stream().await.unwrap();
    let games: Vec<_> = stream.collect().await;

    assert_eq!(games.len(), 2);
}

#[tokio::test]
async fn games_sends_player_and_export_params() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/tournament/abc/games"))
        .and(query_param("player", "bobby"))
        .and(query_param("clocks", "true"))
        .and(query_param("opening", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{\"id\":\"g1\"}\n"))
        .mount(&server)
        .await;

    let stream = client(&server)
        .arena()
        .games("abc")
        .player("bobby")
        .export(GameExportOptions::default().clocks(true).opening(true))
        .stream()
        .await
        .unwrap();
    let games: Vec<_> = stream.collect().await;
    assert_eq!(games.len(), 1);
}

#[tokio::test]
async fn games_pgn_sets_accept_header() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/tournament/abc/games"))
        .and(header("accept", "application/x-chess-pgn"))
        .respond_with(ResponseTemplate::new(200).set_body_string("[Event \"x\"]\n\n1. e4 *"))
        .mount(&server)
        .await;

    let pgn = client(&server).arena().games("abc").pgn().await.unwrap();
    assert!(pgn.contains("1. e4"));
}

#[tokio::test]
async fn update_posts_to_id_path() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/tournament/abc"))
        .and(body_string_contains("name=Renamed"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"id":"abc"}"#))
        .mount(&server)
        .await;
    let arena = client(&server)
        .arena()
        .update("abc", "Renamed", 3.0, 0, 60)
        .send()
        .await
        .unwrap();
    assert_eq!(arena.id, "abc");
}

#[tokio::test]
async fn teams_returns_standings() {
    let server = MockServer::start().await;
    let body = r#"{"id":"abc","teams":[{"rank":1,"id":"t1","score":100}]}"#;
    Mock::given(method("GET"))
        .and(path("/api/tournament/abc/teams"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;
    let standings = client(&server).arena().teams("abc").await.unwrap();
    assert_eq!(standings.teams[0].id, "t1");
}

#[tokio::test]
async fn created_by_streams_arenas() {
    let server = MockServer::start().await;
    let body = "{\"id\":\"a\"}\n{\"id\":\"b\"}\n";
    Mock::given(method("GET"))
        .and(path("/api/user/bob/tournament/created"))
        .and(query_param("nb", "5"))
        .and(query_param("status", "10"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;
    let stream = client(&server)
        .arena()
        .created_by(
            "bob",
            Some(5),
            &[
                LichessTournamentStatus::Created,
                LichessTournamentStatus::Started,
            ],
        )
        .await
        .unwrap();
    let arenas: Vec<_> = stream.collect().await;
    assert_eq!(arenas.len(), 2);
}

#[tokio::test]
async fn get_returns_full_arena() {
    let server = MockServer::start().await;
    let body = r#"{"id":"abc","fullName":"Hourly","nbPlayers":50}"#;
    Mock::given(method("GET"))
        .and(path("/api/tournament/abc"))
        .and(query_param("page", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;
    let arena = client(&server).arena().get("abc", Some(2)).await.unwrap();
    assert_eq!(arena.id, "abc");
}

#[tokio::test]
async fn setup_team_battle_posts_teams() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/tournament/team-battle/abc"))
        .and(body_string_contains("teams=t1%2Ct2"))
        .and(body_string_contains("nbLeaders=3"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"id":"abc"}"#))
        .mount(&server)
        .await;
    let arena = client(&server)
        .arena()
        .setup_team_battle("abc", &["t1", "t2"], 3)
        .await
        .unwrap();
    assert_eq!(arena.id, "abc");
}

#[tokio::test]
async fn played_by_streams_arenas_with_results() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/user/bob/tournament/played"))
        .and(query_param("nb", "3"))
        .and(query_param("performance", "true"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(include_str!("fixtures/arena_played.ndjson")),
        )
        .mount(&server)
        .await;
    let stream = client(&server)
        .arena()
        .played_by("bob", Some(3), Some(true))
        .await
        .unwrap();
    let played: Vec<_> = stream.collect().await;
    let first = played[0].as_ref().unwrap();
    assert_eq!(first.tournament.id, "7Dh4UC56");
    assert!(first.player.rank > 0);
}

#[tokio::test]
async fn withdraw_posts_to_the_withdraw_path() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/tournament/abc/withdraw"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok":true}"#))
        .mount(&server)
        .await;
    client(&server).arena().withdraw("abc").await.unwrap();
}

#[tokio::test]
async fn terminate_posts_to_the_terminate_path() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/tournament/abc/terminate"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok":true}"#))
        .mount(&server)
        .await;
    client(&server).arena().terminate("abc").await.unwrap();
}

#[tokio::test]
async fn get_decodes_spec_example() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/tournament/QITRjufu"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string(include_str!("fixtures/arena_full.json")),
        )
        .mount(&server)
        .await;
    let arena = client(&server).arena().get("QITRjufu", None).await.unwrap();
    assert!(
        arena
            .starts_at
            .is_some_and(|starts_at| starts_at.ends_with('Z'))
    );
    assert_eq!(arena.podium[0].score, Some(148));
    assert!(arena.stats.is_some());
}
