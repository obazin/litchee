//! DTOs for the Arena Tournaments API.

use serde::{Deserialize, Serialize};

use crate::model::tournament::status_code;
use crate::model::{
    LichessColor, LichessLightUser, LichessPerfType, LichessTitle, LichessTournamentStatus,
    LichessVariantInfo, LichessVariantKey, LichessVerdicts,
};

/// An arena clock (`limit` + `increment`, in seconds).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaClock {
    /// Initial time in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Increment per move in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub increment: Option<u32>,
}

/// Perf display info for an arena.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaPerf {
    /// The perf key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<LichessPerfType>,
    /// The perf name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The perf icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The perf's position in Lichess's listings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<i32>,
}

/// A summary of an arena tournament.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessArena {
    /// The tournament id.
    pub id: String,
    /// The full display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    /// The creator's username.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    /// The tournament duration in minutes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutes: Option<u32>,
    /// The clock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock: Option<LichessArenaClock>,
    /// Whether the tournament is rated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rated: Option<bool>,
    /// The number of players.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nb_players: Option<u32>,
    /// Start time (Unix milliseconds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<i64>,
    /// Finish time (Unix milliseconds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finishes_at: Option<i64>,
    /// The lifecycle stage.
    #[serde(with = "status_code", default, skip_serializing_if = "Option::is_none")]
    pub status: Option<LichessTournamentStatus>,
    /// Perf display info.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perf: Option<LichessArenaPerf>,
    /// Seconds until the tournament starts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds_to_start: Option<i64>,
    /// The winner, once finished.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub winner: Option<LichessLightUser>,
    /// The pairing system (always `arena`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    /// The variant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<LichessVariantInfo>,
    /// Whether a maximum rating applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_max_rating: Option<bool>,
    /// The maximum rating to enter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_rating: Option<LichessArenaRatingLimit>,
    /// The minimum rating to enter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_rating: Option<LichessArenaRatingLimit>,
    /// The minimum number of rated games to enter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_rated_games: Option<LichessArenaMinRatedGames>,
    /// Whether bots may enter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bots_allowed: Option<bool>,
    /// The minimum account age to enter, in days.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_account_age_in_days: Option<u32>,
    /// Whether only titled players may enter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only_titled: Option<bool>,
    /// The recurring schedule, for official tournaments.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<LichessArenaSchedule>,
    /// The id of the team entry is restricted to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team_member: Option<String>,
    /// Whether an entry code is needed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub private: Option<bool>,
    /// The starting position, when not the standard one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<LichessArenaPosition>,
    /// The teams, for a team battle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team_battle: Option<LichessArenaTeamBattle>,
}

/// Tournaments grouped by lifecycle stage. `GET /api/tournament`
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaList {
    /// Tournaments not yet started.
    #[serde(default)]
    pub created: Vec<LichessArena>,
    /// Tournaments in progress.
    #[serde(default)]
    pub started: Vec<LichessArena>,
    /// Recently finished tournaments.
    #[serde(default)]
    pub finished: Vec<LichessArena>,
}

/// A player row in an arena standings page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessArenaPlayer {
    /// The player's username.
    pub name: String,
    /// The player's title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<LichessTitle>,
    /// The player's real name, when the tournament discloses it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub real_name: Option<String>,
    /// The player's current rank.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rank: Option<u32>,
    /// The player's rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u32>,
    /// The player's score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<u32>,
    /// The player's flair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flair: Option<String>,
    /// Deprecated patron flag; prefer `patron_color`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patron: Option<bool>,
    /// The chosen Patron wing color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patron_color: Option<u8>,
    /// The player's score sheet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<LichessArenaSheet>,
}

/// A page of arena standings.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaStanding {
    /// The page number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    /// The players on this page.
    #[serde(default)]
    pub players: Vec<LichessArenaPlayer>,
}

/// Full details of an arena tournament. `GET /api/tournament/{id}`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessArenaFull {
    /// The tournament id.
    pub id: String,
    /// The full display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    /// Whether the tournament is rated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rated: Option<bool>,
    /// The clock.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock: Option<LichessArenaClock>,
    /// The duration in minutes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutes: Option<u32>,
    /// The creator's username.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    /// Seconds until the tournament starts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds_to_start: Option<i64>,
    /// Seconds until the tournament finishes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds_to_finish: Option<i64>,
    /// Whether the tournament has finished.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_finished: Option<bool>,
    /// Whether pairings are closed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pairings_closed: Option<bool>,
    /// Start time, as the ISO 8601 / RFC 3339 timestamp Lichess sends here
    /// (e.g. `2026-12-05T23:30:00Z`), unlike [`LichessArena::starts_at`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<String>,
    /// The number of players.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nb_players: Option<u32>,
    /// Perf display info.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perf: Option<LichessArenaPerf>,
    /// The current standings page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standing: Option<LichessArenaStanding>,
    /// The authenticated user's username, if entered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub my_username: Option<String>,
    /// The pairing system (always `arena`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    /// The variant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<LichessVariantKey>,
    /// The description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// How the tournament is promoted on the site.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spotlight: Option<LichessArenaSpotlight>,
    /// Whether players may berserk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub berserkable: Option<bool>,
    /// Whether the tournament finished recently.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_recently_finished: Option<bool>,
    /// Whether the authenticated user may enter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verdicts: Option<LichessVerdicts>,
    /// The quote shown on the tournament page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<LichessArenaQuote>,
    /// The player the tournament is named after.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub great_player: Option<LichessArenaGreatPlayer>,
    /// The usernames allowed to enter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_list: Option<Vec<String>>,
    /// Whether a maximum rating applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_max_rating: Option<bool>,
    /// The maximum rating to enter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_rating: Option<LichessArenaRatingLimit>,
    /// The minimum rating to enter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_rating: Option<LichessArenaRatingLimit>,
    /// The minimum number of rated games to enter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_rated_games: Option<LichessArenaMinRatedGames>,
    /// Whether bots may enter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bots_allowed: Option<bool>,
    /// The minimum account age to enter, in days.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_account_age_in_days: Option<u32>,
    /// Whether only titled players may enter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only_titled: Option<bool>,
    /// The recurring schedule, for official tournaments.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<LichessArenaSchedule>,
    /// The top games being played.
    #[serde(default)]
    pub duels: Vec<LichessArenaDuel>,
    /// The featured game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub featured: Option<LichessArenaFeatured>,
    /// The top three, once finished.
    #[serde(default)]
    pub podium: Vec<LichessArenaPodiumPlayer>,
    /// Aggregate statistics, once finished.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stats: Option<LichessArenaStats>,
}

/// One entry in an arena results stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaResult {
    /// The player's final rank.
    pub rank: u32,
    /// The player's score.
    pub score: u32,
    /// The player's rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u32>,
    /// The player's username.
    pub username: String,
    /// The player's title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<LichessTitle>,
    /// The player's tournament performance rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performance: Option<u32>,
    /// The player's flair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flair: Option<String>,
    /// The chosen Patron wing color.
    #[serde(
        rename = "patronColor",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub patron_color: Option<u8>,
    /// The score sheet, when requested with `sheet`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<LichessArenaSheet>,
    /// The player's team, in a team battle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team: Option<String>,
}

/// A team's standing in a team-battle arena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessTeamBattleTeam {
    /// The team's rank.
    pub rank: u32,
    /// The team id.
    pub id: String,
    /// The team's score.
    pub score: u32,
    /// The leading players of the team.
    #[serde(default)]
    pub players: Vec<LichessTeamBattlePlayer>,
}

/// The team standings of a team-battle arena.
/// `GET /api/tournament/{id}/teams`
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessTeamBattleStandings {
    /// The tournament id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The teams, best first.
    #[serde(default)]
    pub teams: Vec<LichessTeamBattleTeam>,
}

/// A rating limit to enter an arena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaRatingLimit {
    /// The category the rating is taken from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perf: Option<LichessPerfType>,
    /// The rating.
    pub rating: u32,
}

/// A minimum number of rated games to enter an arena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaMinRatedGames {
    /// The number of games.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nb: Option<u32>,
}

/// The recurring schedule of an official arena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaSchedule {
    /// How often it runs, e.g. `hourly`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub freq: Option<String>,
    /// The speed, e.g. `bullet`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<String>,
}

/// The custom starting position of an arena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaPosition {
    /// The position name.
    pub name: String,
    /// The position (FEN).
    pub fen: String,
    /// The ECO code, for a known opening.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eco: Option<String>,
    /// A page describing the opening.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// The teams of a team battle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessArenaTeamBattle {
    /// The team ids.
    #[serde(default)]
    pub teams: Vec<String>,
    /// How many leaders count towards a team score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nb_leaders: Option<u32>,
}

/// A player's score sheet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaSheet {
    /// The points of each game, one digit per game, latest first.
    pub scores: String,
    /// Whether the player is on a winning streak.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fire: Option<bool>,
}

/// How an arena is promoted on the site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaSpotlight {
    /// The headline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headline: Option<String>,
}

/// A quote shown on an arena page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaQuote {
    /// The quote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Who said it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
}

/// The player an arena is named after.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaGreatPlayer {
    /// The name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// A page about the player.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// A player in a [`LichessArenaDuel`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaDuelPlayer {
    /// The player's name.
    #[serde(rename = "n", default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The player's rating.
    #[serde(rename = "r", default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u32>,
    /// The player's rank.
    #[serde(rename = "k", default, skip_serializing_if = "Option::is_none")]
    pub rank: Option<u32>,
}

/// A top game being played in an arena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaDuel {
    /// The game id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The two players.
    #[serde(rename = "p", default)]
    pub players: Vec<LichessArenaDuelPlayer>,
}

/// A player in the featured game of an arena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaFeaturedPlayer {
    /// The player's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The player's id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The player's rank.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rank: Option<u32>,
    /// The player's rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u32>,
}

/// The clocks of the featured game of an arena, in seconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaFeaturedClock {
    /// White's remaining time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub white: Option<u32>,
    /// Black's remaining time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub black: Option<u32>,
}

/// The featured game of an arena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessArenaFeatured {
    /// The game id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The position (FEN).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fen: Option<String>,
    /// The side shown at the bottom of the board.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orientation: Option<LichessColor>,
    /// The side to move.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<LichessColor>,
    /// The last move in UCI.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_move: Option<String>,
    /// The white player.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub white: Option<LichessArenaFeaturedPlayer>,
    /// The black player.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub black: Option<LichessArenaFeaturedPlayer>,
    /// The clocks.
    #[serde(rename = "c", default, skip_serializing_if = "Option::is_none")]
    pub clock: Option<LichessArenaFeaturedClock>,
}

/// Game counts of a player on the podium.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaPodiumGames {
    /// Games played.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<u32>,
    /// Games berserked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub berserk: Option<u32>,
    /// Games won.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub win: Option<u32>,
}

/// A player on the podium of a finished arena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessArenaPodiumPlayer {
    /// The player's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The player's title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<LichessTitle>,
    /// The player's flair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flair: Option<String>,
    /// Deprecated patron flag; prefer `patron_color`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patron: Option<bool>,
    /// The chosen Patron wing color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patron_color: Option<u8>,
    /// The final rank.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rank: Option<u32>,
    /// The rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u32>,
    /// The score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<u32>,
    /// Game counts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nb: Option<LichessArenaPodiumGames>,
    /// The performance rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performance: Option<u32>,
}

/// Aggregate statistics of a finished arena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LichessArenaStats {
    /// Games played.
    pub games: u32,
    /// Moves played.
    pub moves: u32,
    /// Games won by White.
    pub white_wins: u32,
    /// Games won by Black.
    pub black_wins: u32,
    /// Drawn games.
    pub draws: u32,
    /// Berserks.
    pub berserks: u32,
    /// The average rating.
    pub average_rating: u32,
}

/// A user's result in an arena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaPlayedResult {
    /// Games played.
    pub games: u32,
    /// The score.
    pub score: u32,
    /// The final rank.
    pub rank: u32,
    /// The performance rating, when requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performance: Option<u32>,
}

/// An arena a user has played, with their result.
/// `GET /api/user/{username}/tournament/played`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessArenaPlayed {
    /// The tournament.
    pub tournament: LichessArena,
    /// The user's result.
    pub player: LichessArenaPlayedResult,
}

/// A leading player of a team in a team battle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LichessTeamBattlePlayer {
    /// The player.
    pub user: LichessLightUser,
    /// The player's score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_arena_list() {
        let json = r#"{"created":[],"started":[{"id":"abc","fullName":"Hourly",
            "clock":{"limit":300,"increment":0},"nbPlayers":50,"status":20}],
            "finished":[]}"#;
        let list: LichessArenaList = serde_json::from_str(json).unwrap();
        assert_eq!(list.started.len(), 1);
        assert_eq!(list.started[0].nb_players, Some(50));
    }

    #[test]
    fn parses_full_arena_with_standing_and_aggregates() {
        let json = r#"{"id":"abc","fullName":"Hourly","nbPlayers":50,
            "standing":{"page":1,"players":[{"name":"A","rank":1,"score":10,
                "realName":"Alice Adams"}]},
            "duels":[{"id":"g1","p":[{"n":"A","r":1500,"k":1},{"n":"B","r":1400,"k":2}]}],
            "startsAt":"2026-12-25T17:00:30Z"}"#;
        let full: LichessArenaFull = serde_json::from_str(json).unwrap();
        let player = &full.standing.unwrap().players[0];
        assert_eq!(player.name, "A");
        assert_eq!(player.real_name.as_deref(), Some("Alice Adams"));
    }
}
