//! Integration tests for the Teams API.

// CLAUDE.md rule 2 scopes the 20-line function cap to src/; integration
// tests sit outside that boundary, so a linear arrange/assert case may
// run long rather than be split for the sake of the count.
#![allow(clippy::too_many_lines)]

use futures_util::StreamExt;
use litchee::LichessClient;
use litchee::api::social::teams::TeamTournamentQuery;
use litchee::model::LichessTitle;
use litchee::model::LichessTournamentStatus;
use wiremock::matchers::{body_string_contains, method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn client(server: &MockServer) -> LichessClient {
    LichessClient::builder()
        .base_url(&server.uri().parse().expect("mock uri is a valid url"))
        .token("test-token")
        .build()
        .expect("client builds")
}

#[tokio::test]
async fn get_returns_a_team() {
    let server = MockServer::start().await;
    let body = r#"{"id":"coders","name":"Coders","nbMembers":42}"#;
    Mock::given(method("GET"))
        .and(path("/api/team/coders"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let team = client(&server).teams().get("coders").await.unwrap();

    assert_eq!(team.nb_members, Some(42));
}

#[tokio::test]
async fn all_paginates() {
    let server = MockServer::start().await;
    let body = r#"{"currentPage":1,"maxPerPage":15,"currentPageResults":[],
        "previousPage":null,"nextPage":2,"nbResults":30,"nbPages":2}"#;
    Mock::given(method("GET"))
        .and(path("/api/team/all"))
        .and(query_param("page", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let page = client(&server).teams().all(1).await.unwrap();

    assert_eq!(page.nb_pages, 2);
}

#[tokio::test]
async fn members_streams_light_members() {
    let server = MockServer::start().await;
    let body = concat!(
        r#"{"name":"Mary","flair":"nature.crab","id":"mary","url":"https://lichess.org/@/Mary","joinedTeamAt":1789044568734}"#,
        "\n",
        r#"{"name":"Bob","id":"bob","title":"GM","joinedTeamAt":1789044000000}"#,
        "\n",
    );
    Mock::given(method("GET"))
        .and(path("/api/team/coders/users"))
        .and(query_param_is_missing("full"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let stream = client(&server).teams().members("coders").await.unwrap();
    let members: Vec<_> = stream.map(Result::unwrap).collect().await;

    assert_eq!(members.len(), 2);
    assert_eq!(members[0].user.name, "Mary");
    assert_eq!(members[0].joined_team_at, Some(1_789_044_568_734));
    assert_eq!(
        members[0].url.as_deref(),
        Some("https://lichess.org/@/Mary")
    );
    assert_eq!(members[1].user.id, "bob");
    assert_eq!(members[1].user.title, Some(LichessTitle::Gm));
}

#[tokio::test]
async fn members_full_streams_user_profiles() {
    let server = MockServer::start().await;
    let body = "{\"id\":\"a\",\"username\":\"A\"}\n{\"id\":\"b\",\"username\":\"B\"}\n";
    Mock::given(method("GET"))
        .and(path("/api/team/coders/users"))
        .and(query_param("full", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let stream = client(&server)
        .teams()
        .members_full("coders")
        .await
        .unwrap();
    let members: Vec<_> = stream.map(Result::unwrap).collect().await;

    assert_eq!(members.len(), 2);
    assert_eq!(members[1].username, "B");
}

#[tokio::test]
async fn join_posts_message_and_password() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/team/coders/join"))
        .and(body_string_contains("message=hi"))
        .and(body_string_contains("password=secret"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok":true}"#))
        .mount(&server)
        .await;

    client(&server)
        .teams()
        .join("coders", Some("hi"), Some("secret"))
        .await
        .unwrap();
}

#[tokio::test]
async fn accept_request_posts_to_the_path() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/team/coders/request/mary/accept"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok":true}"#))
        .mount(&server)
        .await;

    client(&server)
        .teams()
        .accept_request("coders", "mary")
        .await
        .unwrap();
}

#[tokio::test]
async fn arena_tournaments_streams() {
    let server = MockServer::start().await;
    let body = "{\"id\":\"a\"}\n{\"id\":\"b\"}\n";
    Mock::given(method("GET"))
        .and(path("/api/team/coders/arena"))
        .and(query_param("max", "10"))
        .and(query_param("name", "Weekly"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;
    let stream = client(&server)
        .teams()
        .arena_tournaments(
            "coders",
            &TeamTournamentQuery::default().max(10).name("Weekly"),
        )
        .await
        .unwrap();
    let arenas: Vec<_> = stream.collect().await;
    assert_eq!(arenas.len(), 2);
}

#[tokio::test]
async fn of_user_returns_teams() {
    let server = MockServer::start().await;
    let body = r#"[{"id":"coders","name":"Coders"},{"id":"chess","name":"Chess"}]"#;
    Mock::given(method("GET"))
        .and(path("/api/team/of/mary"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let teams = client(&server).teams().of_user("mary").await.unwrap();

    assert_eq!(teams.len(), 2);
    assert_eq!(teams[0].id, "coders");
}

#[tokio::test]
async fn search_paginates() {
    let server = MockServer::start().await;
    let body = r#"{"currentPage":1,"maxPerPage":15,"currentPageResults":[],
        "previousPage":null,"nextPage":2,"nbResults":30,"nbPages":2}"#;
    Mock::given(method("GET"))
        .and(path("/api/team/search"))
        .and(query_param("text", "chess"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let page = client(&server).teams().search("chess", 1).await.unwrap();

    assert_eq!(page.next_page, Some(2));
}

#[tokio::test]
async fn quit_posts_to_the_path() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/team/coders/quit"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok":true}"#))
        .mount(&server)
        .await;

    client(&server).teams().quit("coders").await.unwrap();
}

#[tokio::test]
async fn kick_posts_to_the_path() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/team/coders/kick/mary"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok":true}"#))
        .mount(&server)
        .await;

    client(&server)
        .teams()
        .kick("coders", "mary")
        .await
        .unwrap();
}

#[tokio::test]
async fn message_all_posts_the_message() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/team/coders/pm-all"))
        .and(body_string_contains("message=hello"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok":true}"#))
        .mount(&server)
        .await;

    client(&server)
        .teams()
        .message_all("coders", "hello")
        .await
        .unwrap();
}

#[tokio::test]
async fn updates_returns_paginated_updates() {
    let server = MockServer::start().await;
    let body = r#"{"updates":{"currentPage":1,"maxPerPage":15,
        "currentPageResults":[{"msg":{"id":"u1","date":1700000000000,
        "sender":{"id":"t","name":"T"},"team":{"id":"coders","name":"Coders"},
        "text":"hello"},"seen":false}],"previousPage":null,"nextPage":null,
        "nbResults":1,"nbPages":1},
        "byTeam":[{"team":{"id":"coders","name":"Coders"},"last":1700000000000,"unread":2}]}"#;
    Mock::given(method("GET"))
        .and(path("/team/updates"))
        .and(query_param("page", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let updates = client(&server).teams().updates(1).await.unwrap();

    assert_eq!(updates.updates.current_page_results[0].msg.id, "u1");
    assert_eq!(updates.by_team[0].unread, 2);
}

#[tokio::test]
async fn team_updates_returns_updates_for_one_team() {
    let server = MockServer::start().await;
    let body = r#"{"team":{"id":"coders","name":"Coders"},"subscribed":true,
        "updates":{"currentPage":1,"maxPerPage":15,"currentPageResults":[],
        "previousPage":null,"nextPage":null,"nbResults":0,"nbPages":1},"byTeam":[]}"#;
    Mock::given(method("GET"))
        .and(path("/team/updates/coders"))
        .and(query_param("page", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let updates = client(&server)
        .teams()
        .team_updates("coders", 2)
        .await
        .unwrap();

    assert_eq!(updates.team.id, "coders");
    assert!(updates.subscribed);
}

#[tokio::test]
async fn join_requests_returns_requests() {
    let server = MockServer::start().await;
    let body = r#"[{"request":{"teamId":"coders","userId":"mary","date":1,"message":"hi"},
        "user":{"id":"mary","username":"Mary"}}]"#;
    Mock::given(method("GET"))
        .and(path("/api/team/coders/requests"))
        .and(query_param("declined", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let requests = client(&server)
        .teams()
        .join_requests("coders", Some(true))
        .await
        .unwrap();

    assert_eq!(requests[0].request.user_id, "mary");
}

#[tokio::test]
async fn decline_request_posts_to_the_path() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/team/coders/request/mary/decline"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"ok":true}"#))
        .mount(&server)
        .await;

    client(&server)
        .teams()
        .decline_request("coders", "mary")
        .await
        .unwrap();
}

#[tokio::test]
async fn swiss_tournaments_streams() {
    let server = MockServer::start().await;
    let body = concat!(
        r#"{"id":"a","startsAt":"2026-12-05T23:30:00Z","nextRound":{"at":"2026-12-05T23:30:00Z","in":60}}"#,
        "\n",
        r#"{"id":"b","startsAt":"2026-12-06T02:30:00Z"}"#,
        "\n",
    );
    Mock::given(method("GET"))
        .and(path("/api/team/coders/swiss"))
        .and(query_param("status", "started"))
        .respond_with(ResponseTemplate::new(200).set_body_string(body))
        .mount(&server)
        .await;

    let stream = client(&server)
        .teams()
        .swiss_tournaments(
            "coders",
            &TeamTournamentQuery::default().status(LichessTournamentStatus::Started),
        )
        .await
        .unwrap();
    let swisses: Vec<_> = stream.collect().await;

    assert_eq!(swisses.len(), 2);
    let first = swisses[0].as_ref().unwrap();
    assert_eq!(first.starts_at.as_deref(), Some("2026-12-05T23:30:00Z"));
}
