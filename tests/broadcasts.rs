//! Integration tests for the Broadcasts API.

// CLAUDE.md rule 2 scopes the 20-line function cap to src/; integration
// tests sit outside that boundary, so a linear arrange/assert case may
// run long rather than be split for the sake of the count.
#![allow(clippy::too_many_lines)]

use futures_util::StreamExt;
use litchee::LichessClient;
use litchee::api::broadcasting::broadcasts::{
    BroadcastCustomPoints, BroadcastCustomScoring, BroadcastGrouping, BroadcastTourInfo,
    LichessBroadcastTiebreak, LichessFideTimeControl,
};
use litchee::model::PgnExportOptions;
use wiremock::matchers::{body_string_contains, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(server: &MockServer) -> LichessClient {
    LichessClient::builder()
        .base_url(&server.uri().parse().expect("mock uri is a valid url"))
        .build()
        .expect("client builds")
}

#[tokio::test]
async fn official_streams_broadcasts() {
    let server = MockServer::start().await;
    let body = concat!(
        r#"{"tour":{"id":"a","name":"One"},"rounds":[{"id":"r1","name":"R1"}]}"#,
        "\n",
        r#"{"tour":{"id":"b","name":"Two"},"rounds":[]}"#,
        "\n",
    );
    Mock::given(method("GET"))
        .and(path("/api/broadcast"))
        .and(query_param("nb", "20"))
        .and(query_param("live", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let stream = client(&server)
        .broadcasts()
        .official(Some(20), None, Some(true))
        .await
        .unwrap();
    let broadcasts: Vec<_> = stream.collect().await;

    assert_eq!(broadcasts.len(), 2);
    assert_eq!(broadcasts[0].as_ref().unwrap().tour.name, "One");
}

#[tokio::test]
async fn get_tournament_returns_rounds() {
    let server = MockServer::start().await;
    let body = r#"{"tour":{"id":"abc","name":"World Champ","slug":"wc"},
        "rounds":[{"id":"r1","name":"Round 1","rated":true,"finished":false}]}"#;
    Mock::given(method("GET"))
        .and(path("/api/broadcast/abc"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let broadcast = client(&server)
        .broadcasts()
        .get_tournament("abc")
        .await
        .unwrap();

    assert_eq!(broadcast.rounds[0].id, "r1");
    assert!(broadcast.group.is_none());
}

/// `GET /api/broadcast/{id}` returns the whole group as an object (spec schema
/// `BroadcastWithRoundsAndFullGroup`), plus player photos. The fixture is the
/// spec's documented example with a group and a photo in the shape the live API
/// sends; decoding it used to fail with "expected a string".
#[tokio::test]
async fn get_tournament_decodes_full_group() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/broadcast/z0ySxJ2n"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(include_str!("fixtures/broadcast_tournament.json")),
        )
        .mount(&server)
        .await;

    let broadcast = client(&server)
        .broadcasts()
        .get_tournament("z0ySxJ2n")
        .await
        .unwrap();

    let group = broadcast.group.as_ref().expect("the fixture has a group");
    assert_eq!(group.name, "Knight Invitational 2026");
    let tours: Vec<(&str, bool, bool)> = group
        .tours
        .iter()
        .map(|tour| (tour.id.as_str(), tour.active, tour.live))
        .collect();
    assert_eq!(
        tours,
        [("z0ySxJ2n", true, true), ("Wm7sKe2Q", false, false)]
    );
    assert_eq!(broadcast.rounds.len(), 2);
    assert_eq!(broadcast.rounds[0].finished_at, Some(1_796_188_767_157));
    assert_eq!(broadcast.rounds[1].ongoing, Some(true));
    assert_eq!(broadcast.default_round_id.as_deref(), Some("ymK2ujEG"));
    assert_eq!(broadcast.photos["1503014"].credit.as_deref(), Some("FIDE"));
}

#[tokio::test]
async fn round_pgn_returns_text() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/broadcast/round/r1.pgn"))
        .and(query_param("clocks", "false"))
        .and(query_param("comments", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_string("[Event \"Round 1\"]\n\n1. e4 *"))
        .mount(&server)
        .await;

    let pgn = client(&server)
        .broadcasts()
        .round_pgn(
            "r1",
            &PgnExportOptions::default().clocks(false).comments(true),
        )
        .await
        .unwrap();

    assert!(pgn.contains("Round 1"));
}

#[tokio::test]
async fn reset_round_posts_to_reset() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/broadcast/round/r1/reset"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok":true}"#))
        .mount(&server)
        .await;

    client(&server)
        .broadcasts()
        .reset_round("r1")
        .await
        .unwrap();
}

#[tokio::test]
async fn top_returns_active_and_upcoming() {
    let server = MockServer::start().await;
    let body = r#"{"active":[{"tour":{"id":"a","name":"A"},"rounds":[]}],"upcoming":[],"past":{"currentPage":1,"maxPerPage":20,"currentPageResults":[],"previousPage":null,"nextPage":null}}"#;
    Mock::given(method("GET"))
        .and(path("/api/broadcast/top"))
        .and(query_param("page", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;
    let top = client(&server)
        .broadcasts()
        .top(Some(1), None)
        .await
        .unwrap();
    assert_eq!(top.active[0].tour.id, "a");
}

#[tokio::test]
async fn search_paginates() {
    let server = MockServer::start().await;
    let body = r#"{"currentPage":1,"maxPerPage":20,"currentPageResults":[],"previousPage":null,"nextPage":2}"#;
    Mock::given(method("GET"))
        .and(path("/api/broadcast/search"))
        .and(query_param("q", "wch"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;
    let page = client(&server).broadcasts().search("wch", 1).await.unwrap();
    assert_eq!(page.next_page, Some(2));
}

#[tokio::test]
async fn create_tour_posts_to_new() {
    let server = MockServer::start().await;
    let body = r#"{"tour":{"id":"t1","name":"My Tour"},"rounds":[]}"#;
    Mock::given(method("POST"))
        .and(path("/broadcast/new"))
        .and(body_string_contains("name=My+Tour"))
        .and(body_string_contains("tier=5"))
        .and(body_string_contains("showScores=true"))
        .and(body_string_contains("info.format=8-player+round-robin"))
        .and(body_string_contains("info.tc=Classical"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;
    let tour = client(&server)
        .broadcasts()
        .create_tour("My Tour")
        .tier(5)
        .show_scores(true)
        .info(
            BroadcastTourInfo::default()
                .format("8-player round-robin")
                .tc("Classical"),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(tour.tour.id, "t1");
}

#[tokio::test]
async fn create_tour_posts_tiebreaks_and_grouping() {
    let server = MockServer::start().await;
    let body = r#"{"tour":{"id":"t2","name":"Grouped"},"rounds":[]}"#;
    Mock::given(method("POST"))
        .and(path("/broadcast/new"))
        // Bodies are percent-encoded: %5B0%5D decodes to [0].
        .and(body_string_contains("tiebreaks%5B0%5D=BH"))
        .and(body_string_contains("tiebreaks%5B1%5D=AOB"))
        .and(body_string_contains("grouping.info.name=Olympiad"))
        .and(body_string_contains("grouping.scoreGroups%5B0%5D=a%2Cb"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;
    let tour = client(&server)
        .broadcasts()
        .create_tour("Grouped")
        .tiebreaks(&[LichessBroadcastTiebreak::Bh, LichessBroadcastTiebreak::Aob])
        .grouping(
            BroadcastGrouping::default()
                .name("Olympiad")
                .tours("a,b")
                .score_group("a,b"),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(tour.tour.id, "t2");
}

#[tokio::test]
async fn push_pgn_posts_body() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/broadcast/round/r1/push"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(include_str!("fixtures/broadcast_push.json")),
        )
        .mount(&server)
        .await;
    let result = client(&server)
        .broadcasts()
        .push_pgn("r1", "1. e4 *")
        .await
        .unwrap();
    assert_eq!(result.games[0].moves, Some(2));
    assert_eq!(result.games[0].tags["White"], "Player 1");
}

#[tokio::test]
async fn players_returns_entries() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/broadcast/t1/players"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string(r#"[{"name":"Carlsen","fideId":1503014}]"#),
        )
        .mount(&server)
        .await;
    let players = client(&server).broadcasts().players("t1").await.unwrap();
    assert_eq!(players[0].name, "Carlsen");
}

#[tokio::test]
async fn players_capture_performance_ratings() {
    let server = MockServer::start().await;
    let body = concat!(
        r#"[{"name":"Carlsen","performances":{"#,
        r#""standard":{"rating":2850,"isUncertain":false},"#,
        r#""blitz":{"rating":2900,"isUncertain":true}}}]"#,
    );
    Mock::given(method("GET"))
        .and(path("/broadcast/t1/players"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let players = client(&server).broadcasts().players("t1").await.unwrap();
    let performances = players[0].performances.as_ref().unwrap();
    let standard = &performances[&LichessFideTimeControl::Standard];
    assert_eq!((standard.rating, standard.is_uncertain), (2850, false));
    let blitz = &performances[&LichessFideTimeControl::Blitz];
    assert_eq!((blitz.rating, blitz.is_uncertain), (2900, true));
}

#[tokio::test]
async fn by_user_returns_a_page() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/broadcast/by/thibault"))
        .and(query_param("page", "2"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(include_str!("fixtures/broadcasts_by_user.json")),
        )
        .mount(&server)
        .await;
    let page = client(&server)
        .broadcasts()
        .by_user("thibault", Some(2), None)
        .await
        .unwrap();
    assert_eq!(page.current_page_results[0].tour.id, "NF8u4dsL");
}

#[tokio::test]
async fn my_rounds_streams_rounds() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/broadcast/my-rounds"))
        .and(query_param("nb", "5"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(include_str!("fixtures/broadcast_my_rounds.ndjson")),
        )
        .mount(&server)
        .await;
    let stream = client(&server)
        .broadcasts()
        .my_rounds(Some(5))
        .await
        .unwrap();
    let rounds: Vec<_> = stream.collect().await;
    let first = rounds[0].as_ref().unwrap();
    assert_eq!(first.round.id, "SNOPNYlX");
    assert_eq!(first.study.writeable, Some(true));
}

#[tokio::test]
async fn round_returns_round_view() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/broadcast/wc/round-1/r1"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(include_str!("fixtures/broadcast_round.json")),
        )
        .mount(&server)
        .await;
    let view = client(&server)
        .broadcasts()
        .round("wc", "round-1", "r1")
        .await
        .unwrap();
    assert_eq!(view.round.id, "ZpRw34eP");
    let scoring = view.round.custom_scoring.unwrap();
    assert!((scoring.black.draw - 0.5).abs() < f64::EPSILON);
    assert_ne!(view.games.len(), 0);
}

#[tokio::test]
async fn all_rounds_pgn_returns_text() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/broadcast/abc.pgn"))
        .respond_with(ResponseTemplate::new(200).set_body_string("[Event \"Tour\"]\n\n1. e4 *"))
        .mount(&server)
        .await;

    let pgn = client(&server)
        .broadcasts()
        .all_rounds_pgn("abc", &PgnExportOptions::default())
        .await
        .unwrap();

    assert!(pgn.contains("Tour"));
}

#[tokio::test]
async fn stream_round_pgn_returns_text() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/stream/broadcast/round/r1.pgn"))
        .respond_with(ResponseTemplate::new(200).set_body_string("[Event \"Live\"]\n\n1. d4 *"))
        .mount(&server)
        .await;

    let pgn = client(&server)
        .broadcasts()
        .stream_round_pgn("r1", &PgnExportOptions::default())
        .await
        .unwrap();

    assert!(pgn.contains("Live"));
}

#[tokio::test]
async fn stream_group_pgn_returns_text() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/stream/broadcast/group/albQx5zq.pgn"))
        .respond_with(ResponseTemplate::new(200).set_body_string("[Event \"Group\"]\n\n1. c4 *"))
        .mount(&server)
        .await;

    let pgn = client(&server)
        .broadcasts()
        .stream_group_pgn("albQx5zq", &PgnExportOptions::default())
        .await
        .unwrap();

    assert!(pgn.contains("Group"));
}

#[tokio::test]
async fn stream_tour_pgn_returns_text() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/stream/broadcast/tour/jfEpUuzg.pgn"))
        .and(query_param("clocks", "false"))
        .respond_with(ResponseTemplate::new(200).set_body_string("[Event \"Tour\"]\n\n1. e4 *"))
        .mount(&server)
        .await;

    let pgn = client(&server)
        .broadcasts()
        .stream_tour_pgn("jfEpUuzg", &PgnExportOptions::default().clocks(false))
        .await
        .unwrap();

    assert!(pgn.contains("Tour"));
}

#[tokio::test]
async fn player_returns_a_single_entry() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/broadcast/t1/players/p1"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(include_str!("fixtures/broadcast_player.json")),
        )
        .mount(&server)
        .await;
    let player = client(&server)
        .broadcasts()
        .player("t1", "p1")
        .await
        .unwrap();
    assert_eq!(player.name, "Player 1");
    assert_eq!(player.games[0].opponent.name, "Player 2");
}

#[tokio::test]
async fn team_standings_returns_entries() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/broadcast/t1/teams/standings"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(include_str!("fixtures/broadcast_team_standings.json")),
        )
        .mount(&server)
        .await;
    let standings = client(&server)
        .broadcasts()
        .team_standings("t1")
        .await
        .unwrap();
    assert_eq!(standings[0].name, "SC Viernheim");
    assert_eq!(standings[0].matches[0].opponent, "SF Berlin");
    assert_ne!(standings[0].players.len(), 0);
}

#[tokio::test]
async fn update_tour_posts_to_edit() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/broadcast/t1/edit"))
        .and(body_string_contains("name=Renamed"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok":true}"#))
        .mount(&server)
        .await;

    client(&server)
        .broadcasts()
        .update_tour("t1", "Renamed")
        .send()
        .await
        .unwrap();
}

#[tokio::test]
async fn create_round_posts_to_new() {
    let server = MockServer::start().await;
    let body = r#"{"round":{"id":"r1","name":"Round 1","slug":"round-1","createdAt":1,"url":"u"},"tour":{"id":"abc","name":"World Champ","slug":"wc","createdAt":1,"url":"u"}}"#;
    Mock::given(method("POST"))
        .and(path("/broadcast/t1/new"))
        .and(body_string_contains("name=Round+1"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let view = client(&server)
        .broadcasts()
        .create_round("t1", "Round 1")
        .send()
        .await
        .unwrap();

    assert_eq!(view.round.id, "r1");
}

#[tokio::test]
async fn create_round_posts_sync_and_scoring_fields() {
    let server = MockServer::start().await;
    let body = r#"{"round":{"id":"r1","name":"Round 1","slug":"round-1","createdAt":1,"url":"u"},"tour":{"id":"abc","name":"World Champ","slug":"wc","createdAt":1,"url":"u"}}"#;
    Mock::given(method("POST"))
        .and(path("/broadcast/t1/new"))
        .and(body_string_contains("syncUrl=https"))
        .and(body_string_contains("period=30"))
        .and(body_string_contains("rated=true"))
        .and(body_string_contains("onlyRound=3"))
        .and(body_string_contains("customScoring.white.win=1.5"))
        .and(body_string_contains("customScoring.black.draw=0.5"))
        .and(body_string_contains("teamCustomScoring.win=2"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let view = client(&server)
        .broadcasts()
        .create_round("t1", "Round 1")
        .sync_url("https://example.org/games.pgn")
        .period(30)
        .rated(true)
        .only_round(3)
        .custom_scoring(BroadcastCustomScoring {
            white: BroadcastCustomPoints {
                win: 1.5,
                draw: 0.5,
            },
            black: BroadcastCustomPoints {
                win: 1.5,
                draw: 0.5,
            },
        })
        .team_custom_scoring(BroadcastCustomPoints {
            win: 2.0,
            draw: 1.0,
        })
        .send()
        .await
        .unwrap();

    assert_eq!(view.round.id, "r1");
}

#[tokio::test]
async fn update_round_sends_patch_query() {
    let server = MockServer::start().await;
    let body = r#"{"round":{"id":"r1","name":"Round 1","slug":"round-1","createdAt":1,"url":"u"},"tour":{"id":"abc","name":"World Champ","slug":"wc","createdAt":1,"url":"u"}}"#;
    Mock::given(method("POST"))
        .and(path("/broadcast/round/r1/edit"))
        .and(query_param("patch", "true"))
        .and(body_string_contains("delay=60"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let view = client(&server)
        .broadcasts()
        .update_round("r1", "Round 1")
        .delay(60)
        .patch(true)
        .send()
        .await
        .unwrap();

    assert_eq!(view.round.id, "r1");
}

#[tokio::test]
async fn update_round_posts_to_edit() {
    let server = MockServer::start().await;
    let body = r#"{"round":{"id":"r1","name":"Round 1","slug":"round-1","createdAt":1,"url":"u"},"tour":{"id":"abc","name":"World Champ","slug":"wc","createdAt":1,"url":"u"}}"#;
    Mock::given(method("POST"))
        .and(path("/broadcast/round/r1/edit"))
        .and(body_string_contains("name=Renamed+Round"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let view = client(&server)
        .broadcasts()
        .update_round("r1", "Renamed Round")
        .send()
        .await
        .unwrap();

    assert_eq!(view.round.id, "r1");
}
