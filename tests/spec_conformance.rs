//! Decodes every example of the vendored Lichess spec with the crate's types.
//!
//! Ignored by default, because the examples live in the spec submodule and must
//! first be converted from YAML. Run it with `just conformance`.
//!
//! It fails when an example does not decode, when decoding drops a documented
//! field, and when an example is not listed here, so a spec update that adds a
//! response cannot go unnoticed.

// CLAUDE.md rule 2 scopes the 20-line function cap to src/; integration
// tests sit outside that boundary, so a linear arrange/assert case may
// run long rather than be split for the sake of the count.
#![allow(clippy::too_many_lines)]

use std::collections::{BTreeSet, HashMap};
use std::fmt::Debug;
use std::path::{Path, PathBuf};

use litchee::api::auth::oauth::*;
use litchee::api::broadcasting::{broadcasts::*, tv::*};
use litchee::api::database::{analysis::*, opening_explorer::*, tablebase::*};
use litchee::api::engine::external_engine::*;
use litchee::api::gameplay::{board::*, bulk_pairing::*, challenges::*, games::*};
use litchee::api::server::version::*;
use litchee::api::social::teams::*;
use litchee::api::tournaments::{arena::*, simuls::*, swiss::*};
use litchee::api::training::{puzzles::*, studies::*};
use litchee::api::users::{account::*, fide::*, players::*};
use litchee::model::*;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

/// Examples the client decodes into something other than a public type: a
/// string, a flag, or nothing. Their endpoints have integration tests.
const WITHOUT_PUBLIC_TYPE: [&str; 5] = [
    "account-getMyEmailAddress",
    "account-getMyKidModeStatus",
    "board-createCorrespondenceSeek",
    "board-createRealTimeSeek",
    "studies-createStudy",
];

/// Paths that are not data: the tag that selects the type of a board event.
const NOT_DATA: [&str; 1] = [".state.type"];

/// Example keys that no field models, on purpose: the key of a game's tournament
/// is in no schema of the move stream.
const WITHOUT_FIELD: [(&str, &str); 1] = [("games-streamGameMoves", "tournamentId")];

/// Examples of a type that documents keeping most of its keys in `other`: the
/// preferences are a large, evolving set of small scalars.
const MOSTLY_CATCH_ALL: [&str; 1] = ["account-getMyPreferences"];

/// The outcome of checking the examples of one directory.
struct Conformance {
    directory: PathBuf,
    checked: BTreeSet<String>,
    problems: Vec<String>,
}

impl Conformance {
    /// Reads one example.
    fn example(&self, name: &str) -> Value {
        let path = self.directory.join(format!("{name}.json"));
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{} is listed here: {error}", path.display()));
        serde_json::from_str(&text).expect("converted examples are JSON")
    }

    /// Checks that an example decodes as `T`, or as a list of `T` for a stream,
    /// without losing a field.
    fn check<T: Debug + DeserializeOwned + Serialize>(&mut self, name: &str) {
        let example = self.example(name);
        self.checked.insert(name.to_owned());
        let items = match (serde_json::from_value::<T>(example.clone()), example) {
            (Err(_), Value::Array(items)) => items,
            (_, example) => vec![example],
        };
        if items.is_empty() {
            self.problems
                .push(format!("{name} is empty, so it checks nothing"));
        }
        let mut dropped = BTreeSet::new();
        for item in items {
            match serde_json::from_value::<T>(item.clone()) {
                Ok(decoded) => {
                    self.report_catch_all(name, &decoded);
                    let encoded = serde_json::to_value(decoded).expect("types serialize");
                    compare(&item, &encoded, "", &mut dropped);
                }
                Err(error) => self
                    .problems
                    .push(format!("{name} does not decode: {error}")),
            }
        }
        let dropped = dropped
            .iter()
            .filter(|path| !NOT_DATA.contains(&path.as_str()));
        self.problems
            .extend(dropped.map(|path| format!("{name} loses {path}")));
    }

    /// Reports the keys of an example that ended up in a catch-all map.
    fn report_catch_all(&mut self, name: &str, decoded: &impl Debug) {
        if MOSTLY_CATCH_ALL.contains(&name) {
            return;
        }
        for key in catch_all_keys(decoded) {
            if !WITHOUT_FIELD.contains(&(name, key.as_str())) {
                self.problems.push(format!("{name} has no field for {key}"));
            }
        }
    }

    /// Reports the examples no check covers. Bare acknowledgements need none.
    fn report_unlisted(&mut self) {
        for name in example_names(&self.directory) {
            let listed = self.checked.contains(&name) || WITHOUT_PUBLIC_TYPE.contains(&&*name);
            if !listed && self.example(&name) != json!({"ok": true}) {
                self.problems
                    .push(format!("{name} is not mapped to a type"));
            }
        }
    }
}

/// The keys left in the catch-all `other` maps of a decoded value, at any depth.
///
/// Such a map is written back as is, so comparing the JSON cannot reveal a field
/// that is missing or misnamed. The pretty debug output lists the keys of a map
/// one level deeper than the field that holds it.
fn catch_all_keys(decoded: &impl Debug) -> BTreeSet<String> {
    let output = format!("{decoded:#?}");
    let mut keys = BTreeSet::new();
    let mut lines = output.lines();
    while let Some(line) = lines.next() {
        let Some(indent) = line.strip_suffix("other: {") else {
            continue;
        };
        let key_start = format!("{indent}    \"");
        let entries = lines
            .by_ref()
            .take_while(|entry| *entry != format!("{indent}}},"));
        let names = entries.filter_map(|entry| entry.strip_prefix(&key_start)?.split('"').next());
        keys.extend(names.map(str::to_owned));
    }
    keys
}

/// The names of the converted examples.
fn example_names(directory: &Path) -> Vec<String> {
    std::fs::read_dir(directory)
        .expect("the examples directory is readable")
        .filter_map(|entry| Some(entry.ok()?.path().file_stem()?.to_str()?.to_owned()))
        .collect()
}

/// Whether a value carries no information, so that omitting it loses nothing.
fn is_empty(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Array(items) => items.is_empty(),
        Value::Object(fields) => fields.is_empty(),
        _ => false,
    }
}

/// Collects the paths whose value differs once decoded and encoded again.
fn compare(expected: &Value, actual: &Value, path: &str, differences: &mut BTreeSet<String>) {
    match (expected, actual) {
        (Value::Object(expected), Value::Object(actual)) => {
            for (name, value) in expected {
                let path = format!("{path}.{name}");
                match actual.get(name) {
                    Some(decoded) => compare(value, decoded, &path, differences),
                    None if is_empty(value) => {}
                    None => {
                        differences.insert(path);
                    }
                }
            }
        }
        (Value::Array(expected), Value::Array(actual)) if expected.len() == actual.len() => {
            for (value, decoded) in expected.iter().zip(actual) {
                compare(value, decoded, &format!("{path}[]"), differences);
            }
        }
        (Value::Number(expected), Value::Number(actual)) => {
            // Integers may come back as floats, and some types hold `f32`.
            let difference = expected.as_f64().unwrap() - actual.as_f64().unwrap();
            if difference.abs() > 1e-3 {
                differences.insert(path.to_owned());
            }
        }
        _ if expected == actual => {}
        _ => {
            differences.insert(path.to_owned());
        }
    }
}

macro_rules! check_all {
    ($conformance:ident, $($type:ty => $($name:literal),+;)+) => {
        $($($conformance.check::<$type>($name);)+)+
    };
}

#[test]
#[ignore = "needs the converted spec examples; run with `just conformance`"]
fn spec_examples_decode_without_loss() {
    let directory = std::env::var("SPEC_EXAMPLES").expect("run this with `just conformance`");
    let mut conformance = Conformance {
        directory: directory.into(),
        checked: BTreeSet::new(),
        problems: Vec::new(),
    };
    check_all! { conformance,
        LichessUserExtended => "account-getMyProfile", "users-getUserPublicData";
        LichessPreferences => "account-getMyPreferences";
        LichessNowPlaying => "account-playing-ai", "account-playing-anon", "account-playing-user";
        LichessCloudEval => "analysis-getCloudEvaluation";
        LichessArenaFull => "arenas-createArena", "arenas-getArenaById", "arenas-updateArena";
        LichessGame => "arenas-exportGamesOfArena", "bulkPairings-exportGamesOfBulkPairing", "games-apiGamesUserJson", "games-apiUserCurrentGameJson", "games-exportBookmarkedGames", "games-exportOneGame", "games-gamesExportIds", "swiss-exportGamesOfSwiss", "tv-getBestOngoingGamesOfTvChannel";
        LichessArenaList => "arenas-getCurrentTournaments";
        LichessArenaResult => "arenas-getResultsOfArena";
        LichessArena => "arenas-getTeamArenaTournaments", "arenas-getTournamentsCreatedByUser";
        LichessArenaPlayed => "arenas-getTournamentsPlayedByUser";
        LichessAiGame => "challenges-challengeAi";
        LichessStreamedGame => "games-streamGamesOfIds", "games-streamGamesOfUsers";
        LichessSpectatorChat => "games-fetchSpectatorChat";
        LichessEngineAnalysis => "externalEngine-analyseWithExternalEngine";
        LichessPuzzleRaceResults => "puzzles-getRaceResults";
        LichessBulkPairings => "bulkPairings-listBulkPairings";
        LichessBroadcastTeamStanding => "broadcasts-getTeamLeaderboardOfBroadcastTournament";
        HashMap<String, Option<LichessTokenInfo>> => "oauth-testMultipleOauthTokens";
        HashMap<String, String> => "challenges-adminChallengeTokens";
        LichessTeamBattleStandings => "arenas-getTeamStandingOfTeamBattle";
        LichessGameChatMessage => "board-fetchPlayerChat", "bot-fetchGameChat";
        LichessBoardEvent => "board-streamBoardGameState-chatLine", "board-streamBoardGameState-gameFull", "board-streamBoardGameState-gameState", "board-streamBoardGameState-opponentGone", "bot-streamBotGameState-chatLine", "bot-streamBotGameState-gameFull", "bot-streamBotGameState-gameState", "bot-streamBotGameState-opponentGone";
        LichessUserExtended => "relations-getMyFollowing";
        LichessUser => "bot-getOnlineBots", "users-getUsersById";
        LichessBroadcastRoundView => "broadcasts-createBroadcastRound", "broadcasts-getBroadcastRound", "broadcasts-getBroadcastRoundWithCustomScoring", "broadcasts-updateBroadcastRound";
        LichessBroadcast => "broadcasts-createBroadcastTournament", "broadcasts-getOfficialBroadcasts";
        LichessBroadcastPage => "broadcasts-getBroadcastsCreatedByUser", "broadcasts-searchBroadcasts";
        LichessBroadcastWithFullGroup => "broadcasts-getBroadcastTournament";
        LichessBroadcastTop => "broadcasts-getPaginatedToBroadcastPreviews";
        LichessBroadcastPlayerEntry => "broadcasts-getPlayer", "broadcasts-getPlayersOfBroadcastTournament";
        LichessBroadcastMyRound => "broadcasts-getYourBroadcastRounds";
        LichessBroadcastPushResult => "broadcasts-pushPgnToBroadcastRound";
        LichessBulkPairing => "bulkPairings-createBulkPairing", "bulkPairings-getBulkPairing";
        LichessChallenge => "challenges-createChallenge", "challenges-showOneChallenge";
        LichessChallenges => "challenges-listYourChallenges";
        LichessOpenChallenge => "challenges-openEndedChallenge";
        LichessEngineWork => "externalEngine-acquireAnalysisRequest";
        LichessExternalEngine => "externalEngine-createExternalEngine", "externalEngine-getExternalEngine", "externalEngine-listExternalEngines", "externalEngine-updateExternalEngine";
        LichessFidePlayer => "fide-getFidePlayer", "fide-getFidePlayer-nullYear", "fide-searchFidePlayers";
        LichessFidePlayerRatings => "fide-getFidePlayerRatings";
        LichessImportedGame => "games-importGame";
        LichessGameMoveUpdate => "games-streamGameMoves";
        LichessBroadcastsExplorerResult => "openingExplorer-broadcasts";
        LichessExplorerResult => "openingExplorer-lichess", "openingExplorer-masters", "openingExplorer-player";
        LichessPuzzleRacer => "puzzles-createAndJoinPuzzleRace";
        LichessPuzzleAndGame => "puzzles-getDailyPuzzle", "puzzles-getNewPuzzle", "puzzles-getPuzzleById";
        LichessPuzzleBatch => "puzzles-getMultiplePuzzlesAtOnce";
        LichessPuzzleReplay => "puzzles-getPuzzlesToReplay";
        LichessStormDashboard => "puzzles-getStormDashboardOfPlayer";
        LichessPuzzleActivity => "puzzles-getYourPuzzleActivity";
        LichessPuzzleDashboard => "puzzles-getYourPuzzleDashboard";
        LichessPuzzleSolveResponse => "puzzles-solveMultiplePuzzlesAtOnce";
        LichessServerVersion => "server-getServerVersion";
        LichessSimuls => "simuls-getCurrentSimuls";
        LichessIncomingEvent => "stream-challenge", "stream-challengeCanceled", "stream-challengeDeclined", "stream-gameFinish", "stream-gameFinish-ai", "stream-gameStart", "stream-gameStart-ai";
        LichessStudyImportResult => "studies-importPgnIntoStudy";
        LichessStudyMetadata => "studies-listStudiesOfUser";
        LichessSwiss => "swiss-createSwiss", "swiss-getSwiss", "swiss-updateSwiss", "teams-getTeamSwissTournaments";
        LichessSwissResult => "swiss-getResultsOfSwiss";
        LichessTablebasePosition => "tablebase-lookupAntichess", "tablebase-lookupAtomic", "tablebase-lookupStandard";
        LichessTeam => "teams-getSingleTeam", "teams-teamsOfPlayer";
        LichessTeamPaginator => "teams-getPopularTeams", "teams-searchTeams";
        LichessTeamRequestWithUser => "teams-getJoinRequests";
        LichessTeamMember => "teams-getMembersOfTeam";
        LichessTeamUpdates => "teams-updates";
        LichessTeamUpdatesOfTeam => "teams-updates-of-team";
        LichessTvChannels => "tv-getCurrentTvGames";
        LichessTvFeedEvent => "tv-streamCurrentTvGame-move", "tv-streamCurrentTvGame-newGame";
        Vec<String> => "users-autocompleteUsernames-list";
        HashMap<String, Vec<LichessLightUserOnline>> => "users-autocompleteUsernames-object";
        HashMap<String, Vec<LichessTopUser>> => "users-getAllTop10";
        LichessLeaderboard => "users-getOneLeaderboard";
        LichessCrosstable => "users-getCrosstable";
        LichessLiveStreamer => "users-getLiveStreamers";
        LichessUserNote => "users-getNotesForUser";
        LichessPerfStat => "users-getPerformanceStatisticsOfAUser";
        LichessRatingHistoryEntry => "users-getRatingHistoryOfAUser";
        LichessUserStatus => "users-getRealTimeUsersStatus";
        LichessApprovedStreamer => "users-getStreamerChannels";
        LichessActivity => "users-getUserActivity";
    }
    conformance.report_unlisted();
    assert!(
        conformance.problems.is_empty(),
        "{} problem(s):\n{}",
        conformance.problems.len(),
        conformance.problems.join("\n")
    );
    println!("{} examples decode without loss", conformance.checked.len());
}
