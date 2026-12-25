//! Every optional request parameter, checked against the wire.
//!
//! Each test sets the options of one builder, then compares the complete set of
//! query and form pairs sent with the names and values the spec documents. A
//! setter used here that is dropped, misnamed or misencoded fails. Options that
//! exclude each other (a clock or days, say) are covered in the concern tests.

// CLAUDE.md rule 2 scopes the 20-line function cap to src/; integration
// tests sit outside that boundary, so a linear arrange/assert case may
// run long rather than be split for the sake of the count.
#![allow(clippy::too_many_lines)]

use std::collections::BTreeMap;

use litchee::LichessClient;
use litchee::api::broadcasting::broadcasts::{
    BroadcastRoundStatus, BroadcastSyncSource, BroadcastTourInfo, BroadcastVisibility,
    LichessFideTimeControl,
};
use litchee::api::database::opening_explorer::LichessExplorerMode;
use litchee::api::gameplay::challenges::{GameRule, LichessChallengeColor};
use litchee::api::gameplay::games::GameSort;
use litchee::api::tournaments::arena::ArenaConditions;
use litchee::api::tournaments::swiss::{SwissChatAccess, SwissConditions, SwissRoundInterval};
use litchee::api::training::studies::{StudyChapterMode, StudyUserSelection, StudyVisibility};
use litchee::api::users::players::UserQuery;
use litchee::model::{
    GameExportOptions, LichessColor, LichessPerfType, LichessSpeed, LichessVariantKey,
};
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, ResponseTemplate};

const FEN: &str = "8/8/8/8/8/8/8/K1k5 w - - 0 1";

/// Starts a server that accepts anything, with a client pointed at it.
async fn setup() -> (MockServer, LichessClient) {
    let server = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_string("{}"))
        .mount(&server)
        .await;
    let url = server.uri().parse().expect("mock uri is a valid url");
    let client = LichessClient::builder()
        .base_url(&url)
        .opening_explorer_url(&url)
        .token("test-token")
        .build()
        .expect("client builds");
    (server, client)
}

/// Asserts the query and form pairs of the only request received. The response
/// body is a placeholder, so callers ignore the result of the call itself.
async fn assert_sent(server: &MockServer, expected: &[(&str, &str)]) {
    let requests = server.received_requests().await.expect("requests recorded");
    assert_eq!(requests.len(), 1, "exactly one request");
    let query = requests[0].url.query_pairs();
    let form = url::form_urlencoded::parse(&requests[0].body);
    let sent: BTreeMap<String, String> = query
        .chain(form)
        .map(|(name, value)| (name.into_owned(), value.into_owned()))
        .collect();
    let expected: BTreeMap<String, String> = expected
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    assert_eq!(sent, expected);
}

#[tokio::test]
async fn challenge_options() {
    let (server, client) = setup().await;
    let _ = client
        .challenges()
        .challenge("bobby")
        .rated(false)
        .days(3)
        .color(LichessChallengeColor::Random)
        .variant(LichessVariantKey::FromPosition)
        .fen(FEN)
        .rules(&[GameRule::NoAbort, GameRule::NoClaimWin])
        .send()
        .await;
    assert_sent(
        &server,
        &[
            ("rated", "false"),
            ("days", "3"),
            ("color", "random"),
            ("variant", "fromPosition"),
            ("fen", FEN),
            ("rules", "noAbort,noClaimWin"),
        ],
    )
    .await;
}

#[tokio::test]
async fn challenge_ai_options() {
    let (server, client) = setup().await;
    let _ = client
        .challenges()
        .challenge_ai(3)
        .days(2)
        .color(LichessChallengeColor::Black)
        .variant(LichessVariantKey::Standard)
        .fen(FEN)
        .send()
        .await;
    assert_sent(
        &server,
        &[
            ("level", "3"),
            ("days", "2"),
            ("color", "black"),
            ("variant", "standard"),
            ("fen", FEN),
        ],
    )
    .await;
}

#[tokio::test]
async fn open_challenge_options() {
    let (server, client) = setup().await;
    let _ = client
        .challenges()
        .create_open()
        .rated(true)
        .days(14)
        .variant(LichessVariantKey::Chess960)
        .name("Club night")
        .fen(FEN)
        .rules(&[GameRule::NoGiveTime, GameRule::NoEarlyDraw])
        .users("alice,bob")
        .expires_at(1_700_000_000_000)
        .send()
        .await;
    assert_sent(
        &server,
        &[
            ("rated", "true"),
            ("days", "14"),
            ("variant", "chess960"),
            ("name", "Club night"),
            ("fen", FEN),
            ("rules", "noGiveTime,noEarlyDraw"),
            ("users", "alice,bob"),
            ("expiresAt", "1700000000000"),
        ],
    )
    .await;
}

#[tokio::test]
async fn seek_options() {
    let (server, client) = setup().await;
    let _ = client
        .board()
        .seek()
        .rated(true)
        .days(5)
        .variant(LichessVariantKey::Atomic)
        .color(LichessChallengeColor::White)
        .rating_range("1500-1800")
        .send()
        .await;
    assert_sent(
        &server,
        &[
            ("rated", "true"),
            ("days", "5"),
            ("variant", "atomic"),
            ("color", "white"),
            ("ratingRange", "1500-1800"),
        ],
    )
    .await;
}

#[tokio::test]
async fn bulk_pairing_options() {
    let (server, client) = setup().await;
    let _ = client
        .bulk_pairing()
        .create("t1:t2")
        .rated(true)
        .pair_at(1_700_000_000_000)
        .start_clocks_at(1_700_000_060_000)
        .variant(LichessVariantKey::FromPosition)
        .days(7)
        .fen(FEN)
        .message("Good luck {player}")
        .rules(&[GameRule::NoRematch])
        .send()
        .await;
    assert_sent(
        &server,
        &[
            ("players", "t1:t2"),
            ("rated", "true"),
            ("pairAt", "1700000000000"),
            ("startClocksAt", "1700000060000"),
            ("variant", "fromPosition"),
            ("days", "7"),
            ("fen", FEN),
            ("message", "Good luck {player}"),
            ("rules", "noRematch"),
        ],
    )
    .await;
}

#[tokio::test]
async fn arena_options() {
    let (server, client) = setup().await;
    let conditions = ArenaConditions::default()
        .min_rating(1500)
        .max_rating(2200)
        .nb_rated_games(20)
        .allow_list("alice,bob")
        .team_member("coders")
        .bots(true)
        .account_age(30);
    let _ = client
        .arena()
        .create("Friday", 3.0, 2, 60)
        .rated(true)
        .variant(LichessVariantKey::Horde)
        .wait_minutes(10)
        .start_date(1_700_000_000_000)
        .position(FEN)
        .berserkable(false)
        .streakable(false)
        .has_chat(true)
        .description("Weekly arena")
        .password("secret")
        .team_battle_by_team("coders")
        .conditions(conditions)
        .send()
        .await;
    assert_sent(
        &server,
        &[
            ("name", "Friday"),
            ("clockTime", "3.0"),
            ("clockIncrement", "2"),
            ("minutes", "60"),
            ("rated", "true"),
            ("variant", "horde"),
            ("waitMinutes", "10"),
            ("startDate", "1700000000000"),
            ("position", FEN),
            ("berserkable", "false"),
            ("streakable", "false"),
            ("hasChat", "true"),
            ("description", "Weekly arena"),
            ("password", "secret"),
            ("teamBattleByTeam", "coders"),
            ("conditions.minRating.rating", "1500"),
            ("conditions.maxRating.rating", "2200"),
            ("conditions.nbRatedGame.nb", "20"),
            ("conditions.allowList", "alice,bob"),
            ("conditions.teamMember.teamId", "coders"),
            ("conditions.bots", "true"),
            ("conditions.accountAge", "30"),
        ],
    )
    .await;
}

#[tokio::test]
async fn swiss_options() {
    let (server, client) = setup().await;
    let conditions = SwissConditions::default()
        .min_rating(1000)
        .max_rating(2000)
        .nb_rated_games(5)
        .allow_list("alice,bob")
        .play_your_games(true);
    let _ = client
        .swiss()
        .create("coders", 300, 3, 7)
        .name("Sunday")
        .rated(false)
        .round_interval(SwissRoundInterval::Seconds(120))
        .starts_at(1_700_000_000_000)
        .variant(LichessVariantKey::Crazyhouse)
        .position(FEN)
        .description("Weekly swiss")
        .password("secret")
        .forbidden_pairings("alice bob")
        .manual_pairings("carol dave")
        .chat_for(SwissChatAccess::TeamMembers)
        .conditions(conditions)
        .send()
        .await;
    assert_sent(
        &server,
        &[
            ("clock.limit", "300"),
            ("clock.increment", "3"),
            ("nbRounds", "7"),
            ("name", "Sunday"),
            ("rated", "false"),
            ("roundInterval", "120"),
            ("startsAt", "1700000000000"),
            ("variant", "crazyhouse"),
            ("position", FEN),
            ("description", "Weekly swiss"),
            ("password", "secret"),
            ("forbiddenPairings", "alice bob"),
            ("manualPairings", "carol dave"),
            ("chatFor", "20"),
            ("conditions.minRating.rating", "1000"),
            ("conditions.maxRating.rating", "2000"),
            ("conditions.nbRatedGame.nb", "5"),
            ("conditions.allowList", "alice,bob"),
            ("conditions.playYourGames", "true"),
        ],
    )
    .await;
}

#[tokio::test]
async fn broadcast_tour_options() {
    let (server, client) = setup().await;
    let info = BroadcastTourInfo::default()
        .format("9-round swiss")
        .tc("90+30")
        .fide_tc(LichessFideTimeControl::Rapid)
        .time_zone("Europe/Paris")
        .location("Paris")
        .players("Carlsen, Caruana")
        .website("https://example.org")
        .standings("https://example.org/standings")
        .regulations("https://example.org/rules");
    let _ = client
        .broadcasts()
        .update_tour("t1", "Open")
        .info(info)
        .visibility(BroadcastVisibility::Unlisted)
        .markdown("Hello")
        .show_scores(true)
        .show_rating_diffs(false)
        .team_table(true)
        .players("1 / Magnus")
        .teams("Team A; 1")
        .tier(4)
        .send()
        .await;
    assert_sent(
        &server,
        &[
            ("name", "Open"),
            ("info.format", "9-round swiss"),
            ("info.tc", "90+30"),
            ("info.fideTC", "rapid"),
            ("info.timeZone", "Europe/Paris"),
            ("info.location", "Paris"),
            ("info.players", "Carlsen, Caruana"),
            ("info.website", "https://example.org"),
            ("info.standings", "https://example.org/standings"),
            ("info.regulations", "https://example.org/rules"),
            ("visibility", "unlisted"),
            ("markdown", "Hello"),
            ("showScores", "true"),
            ("showRatingDiffs", "false"),
            ("teamTable", "true"),
            ("players", "1 / Magnus"),
            ("teams", "Team A; 1"),
            ("tier", "4"),
        ],
    )
    .await;
}

#[tokio::test]
async fn broadcast_round_options() {
    let (server, client) = setup().await;
    let _ = client
        .broadcasts()
        .create_round("t1", "Round 1")
        .sync_source(BroadcastSyncSource::Urls)
        .sync_urls("https://example.org/a.pgn\nhttps://example.org/b.pgn")
        .sync_ids("abcdefgh ijklmnop")
        .sync_users("alice bob")
        .slices("1-4")
        .starts_at(1_700_000_000_000)
        .starts_after_previous(true)
        .status(BroadcastRoundStatus::Started)
        .send()
        .await;
    assert_sent(
        &server,
        &[
            ("name", "Round 1"),
            ("syncSource", "urls"),
            (
                "syncUrls",
                "https://example.org/a.pgn\nhttps://example.org/b.pgn",
            ),
            ("syncIds", "abcdefgh ijklmnop"),
            ("syncUsers", "alice bob"),
            ("slices", "1-4"),
            ("startsAt", "1700000000000"),
            ("startsAfterPrevious", "true"),
            ("status", "started"),
        ],
    )
    .await;
}

#[tokio::test]
async fn user_games_options() {
    let (server, client) = setup().await;
    let _ = client
        .games()
        .export_user("bobby")
        .max(10)
        .since(1_600_000_000_000)
        .until(1_700_000_000_000)
        .vs("alice")
        .rated(true)
        .perf_type(&[LichessPerfType::Blitz, LichessPerfType::KingOfTheHill])
        .color(LichessColor::Black)
        .analysed(true)
        .ongoing(true)
        .finished(false)
        .last_fen(true)
        .with_bookmarked(true)
        .sort(GameSort::DateDesc)
        .export(GameExportOptions::default().tags(false))
        .stream()
        .await;
    assert_sent(
        &server,
        &[
            ("max", "10"),
            ("since", "1600000000000"),
            ("until", "1700000000000"),
            ("vs", "alice"),
            ("rated", "true"),
            ("perfType", "blitz,kingOfTheHill"),
            ("color", "black"),
            ("analysed", "true"),
            ("ongoing", "true"),
            ("finished", "false"),
            ("lastFen", "true"),
            ("withBookmarked", "true"),
            ("sort", "dateDesc"),
            ("tags", "false"),
        ],
    )
    .await;
}

#[tokio::test]
async fn single_game_options() {
    let (server, client) = setup().await;
    let _ = client
        .games()
        .export("abcdefgh")
        .with_bookmarked(true)
        .json()
        .await;
    assert_sent(&server, &[("withBookmarked", "true")]).await;
}

#[tokio::test]
async fn bookmarked_games_options() {
    let (server, client) = setup().await;
    let _ = client
        .games()
        .export_bookmarks()
        .since(1_600_000_000_000)
        .until(1_700_000_000_000)
        .max(5)
        .last_fen(true)
        .sort(GameSort::DateAsc)
        .stream()
        .await;
    assert_sent(
        &server,
        &[
            ("since", "1600000000000"),
            ("until", "1700000000000"),
            ("max", "5"),
            ("lastFen", "true"),
            ("sort", "dateAsc"),
        ],
    )
    .await;
}

#[tokio::test]
async fn study_options() {
    let (server, client) = setup().await;
    let _ = client
        .studies()
        .create_study("Endgames")
        .visibility(StudyVisibility::Unlisted)
        .computer(StudyUserSelection::Owner)
        .explorer(StudyUserSelection::Contributor)
        .cloneable(StudyUserSelection::Member)
        .shareable(StudyUserSelection::Everyone)
        .chat(StudyUserSelection::Nobody)
        .flair("activity.lichess")
        .sticky(true)
        .description(false)
        .send()
        .await;
    assert_sent(
        &server,
        &[
            ("name", "Endgames"),
            ("visibility", "unlisted"),
            ("computer", "owner"),
            ("explorer", "contributor"),
            ("cloneable", "member"),
            ("shareable", "everyone"),
            ("chat", "nobody"),
            ("flair", "activity.lichess"),
            ("sticky", "true"),
            ("description", "false"),
        ],
    )
    .await;
}

#[tokio::test]
async fn study_import_options() {
    let (server, client) = setup().await;
    let _ = client
        .studies()
        .import_pgn("study123", "Chapter", "1. e4 *")
        .orientation(LichessColor::Black)
        .variant(LichessVariantKey::Antichess)
        .mode(StudyChapterMode::Practice)
        .send()
        .await;
    assert_sent(
        &server,
        &[
            ("name", "Chapter"),
            ("pgn", "1. e4 *"),
            ("orientation", "black"),
            ("variant", "antichess"),
            ("mode", "practice"),
        ],
    )
    .await;
}

#[tokio::test]
async fn masters_explorer_options() {
    let (server, client) = setup().await;
    let _ = client
        .opening_explorer()
        .masters(FEN)
        .play("d2d4,d7d5")
        .since("1990")
        .until("2020")
        .moves(5)
        .top_games(3)
        .send()
        .await;
    assert_sent(
        &server,
        &[
            ("fen", FEN),
            ("play", "d2d4,d7d5"),
            ("since", "1990"),
            ("until", "2020"),
            ("moves", "5"),
            ("topGames", "3"),
        ],
    )
    .await;
}

#[tokio::test]
async fn player_explorer_options() {
    let (server, client) = setup().await;
    let _ = client
        .opening_explorer()
        .player("bobby", LichessColor::White, FEN)
        .play("d2d4")
        .variant(LichessVariantKey::Chess960)
        .speeds(&[LichessSpeed::Blitz, LichessSpeed::Rapid])
        .modes(&[LichessExplorerMode::Rated])
        .since("2020-01")
        .until("2024-12")
        .moves(4)
        .recent_games(2)
        .stream()
        .await;
    assert_sent(
        &server,
        &[
            ("player", "bobby"),
            ("color", "white"),
            ("fen", FEN),
            ("play", "d2d4"),
            ("variant", "chess960"),
            ("speeds", "blitz,rapid"),
            ("modes", "rated"),
            ("since", "2020-01"),
            ("until", "2024-12"),
            ("moves", "4"),
            ("recentGames", "2"),
        ],
    )
    .await;
}

#[tokio::test]
async fn user_lookup_options() {
    let (server, client) = setup().await;
    let query = UserQuery::default()
        .trophies(true)
        .profile(false)
        .rank(true)
        .fide_id(true);
    let _ = client.users().get("bobby", &query).await;
    assert_sent(
        &server,
        &[
            ("trophies", "true"),
            ("profile", "false"),
            ("rank", "true"),
            ("fideId", "true"),
        ],
    )
    .await;
}

#[tokio::test]
async fn autocomplete_options() {
    let (server, client) = setup().await;
    let _ = client
        .users()
        .autocomplete("bob")
        .names(true)
        .friend(true)
        .team("coders")
        .tour("tour1234")
        .swiss("swiss123")
        .teacher(true)
        .send()
        .await;
    assert_sent(
        &server,
        &[
            ("term", "bob"),
            ("names", "true"),
            ("friend", "true"),
            ("team", "coders"),
            ("tour", "tour1234"),
            ("swiss", "swiss123"),
            ("teacher", "true"),
        ],
    )
    .await;
}
