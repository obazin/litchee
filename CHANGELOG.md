# Changelog

All notable changes to **litchee** are documented in this file. It is generated
from [Conventional Commits](https://www.conventionalcommits.org) by
[git-cliff](https://git-cliff.org) — edit commit messages, not this file.
## [v0.4.0](https://github.com/obazin/litchee/releases/tag/v0.4.0) — 2026-12-25
Changes since [v0.3.3](https://github.com/obazin/litchee/releases/tag/v0.3.3).


### Breaking changes
- **tablebase:** TablebaseApi::standard takes Option<TablebaseDtc>.
- **engine:** ExternalEngineApi::analyse yields LichessEngineAnalysis. LichessEngineWork has the typed, required fields id, work and engine. Engine variants are LichessUciVariant.
- **oauth:** OAuthApi::test_tokens returns HashMap<String, Option<LichessTokenInfo>>.
- **relations:** RelationsApi::following yields LichessUserExtended; the fields of LichessUser are under its user field.
- **users:** LichessPerfStat::user is a LichessPerfStatUser, and LichessUserStatus::playing is a LichessPlaying. UsersApi::perf_stats and top take LichessPerfType. The documented activity categories moved from LichessActivity::other to named fields. LichessStreamDetails::service is Option<LichessStreamingService>, and LichessMatchup is #[non_exhaustive].
- **studies:** CreateStudyRequest::visibility takes StudyVisibility; computer, explorer, cloneable, shareable and chat take StudyUserSelection.
- **puzzles:** The fields of LichessPuzzleDashboard, LichessStormDashboard and LichessPuzzleReplay are typed and no longer optional. PuzzlesApi::racer returns LichessPuzzleRaceResults. The difficulty is a PuzzleDifficulty, and LichessPuzzlePerf::key is Option<LichessPerfType>.
- **broadcasts:** BroadcastsApi::by_user returns a LichessBroadcastPage, which also replaces LichessBroadcastSearchPage. TourRequest has a target parameter, CreateTour or EditTour, and sending an edit returns (). LichessBroadcastTop, LichessBroadcastRoundView, LichessBroadcastPlayerEntry, LichessBroadcastMyRound and LichessBroadcastPushResult have named, typed fields. team_standings returns LichessBroadcastTeamStanding. The visibility, fide_tc, tiebreaks, sync_source and status setters take enums.
- **tournaments:** LichessArenaFull::starts_at is Option<String>. ArenaApi::played_by yields LichessArenaPlayed. Tournament statuses are LichessTournamentStatus in LichessArena, LichessSwiss, ArenaApi::created_by and TeamTournamentQuery::status. LichessArenaPerf::key is Option<LichessPerfType>, LichessSwiss::variant is Option<LichessVariantKey>, and CreateSwissRequest::chat_for takes SwissChatAccess.
- **board:** SeekRequest::color takes LichessChallengeColor and SeekRequest::send yields LichessSeek. LichessGameEventInfo::source is Option<LichessGameSource>, and the documented fields of LichessGameEventInfo moved from its other map to named fields.
- **challenges:** AiChallengeRequest::send returns LichessAiGame. ChallengesApi::decline takes Option<LichessDeclineReason>. The rules setters of challenges, open challenges and bulk pairings take &[GameRule]. ChallengeRequest::stream yields LichessChallengeUpdate. LichessChallenge::direction is Option<LichessChallengeDirection>.
- **games:** GamesApi::stream_by_users and stream_by_ids yield LichessStreamedGame. UserGamesRequest::perf_type takes &[LichessPerfType] and color takes LichessColor. LichessGame::source and LichessNowPlayingGame::source are Option<LichessGameSource>, and LichessMoveJudgment::name is LichessJudgmentName. The full-message fields of LichessGameMoveUpdate moved from its other map to named fields.
- **model:** LichessPlayTime is now #[non_exhaustive], so it can no longer be built with a struct literal outside the crate.
- **account:** AccountApi::set_kid_mode has been removed because Lichess deleted the POST /api/account/kid endpoint it called. Callers that enabled or disabled kid mode through this client must drop those calls; kid mode can no longer be set via the Lichess API. Reading the flag with AccountApi::kid_mode is unaffected.


### Features
- **opening-explorer:** Model move openings, performance and queue position
- **users:** Add approved streamer channels endpoint
- **games:** Model abortedBy on exported games


### Refactor
- **swiss:** Split the concern into model and request modules
- **arena:** Move the parts of the arena view to their own module
- **games:** Move the stream types to their own module


### Dependencies & spec
- Bump vendored Lichess API spec to v2.0.190
- Bump vendored Lichess API spec to v2.0.189
- **deps:** Bump the cargo-minor-patch group across 1 directory with 3 updates (#111)
## [v0.3.3](https://github.com/obazin/litchee/releases/tag/v0.3.3) — 2026-12-16
Changes since [v0.3.2](https://github.com/obazin/litchee/releases/tag/v0.3.2).


### Breaking changes
- **broadcasts:** `BroadcastsApi::get_tournament` now returns `LichessBroadcastWithFullGroup` instead of `LichessBroadcast`; its `group` is an `Option<LichessBroadcastGroup>`.
## [v0.3.2](https://github.com/obazin/litchee/releases/tag/v0.3.2) — 2026-12-15
Changes since [v0.3.1](https://github.com/obazin/litchee/releases/tag/v0.3.1).


### Features
- **opening-explorer:** Add broadcasts database and new game fields


### Dependencies & spec
- Bump vendored Lichess API spec to v2.0.187
## [v0.3.1](https://github.com/obazin/litchee/releases/tag/v0.3.1) — 2026-12-13
Changes since [v0.3.0](https://github.com/obazin/litchee/releases/tag/v0.3.0).


### Breaking changes
- **swiss:** `LichessSwiss::starts_at` and `LichessSwissNextRound::at` change from `Option<i64>` to `Option<String>`, and `LichessSwissNextRound` no longer implements `Copy`.
## [v0.3.0](https://github.com/obazin/litchee/releases/tag/v0.3.0) — 2026-12-11
Changes since [v0.2.6](https://github.com/obazin/litchee/releases/tag/v0.2.6).


### Breaking changes
- **messaging:** MessagingApi::send gains a fourth parameter dest_token: Option<&str>. Callers of send(username, text) must pass send(username, text, None) to keep the previous behaviour.
- **games:** `LichessNowPlayingGame.variant` changes from
`Option<LichessVariantKey>` to `Option<LichessVariantInfo>`; read the key
through `.key`.


### Features
- **studies:** Add "studies I contribute to" listing endpoint


### Fixes
- **deps:** Bump serde_json to 1.0.157 for RUSTSEC-2026-0649/0650/0659 (#107)


### Documentation
- **readme:** Count the study member listing (185/185 operations)


### Dependencies & spec
- Bump vendored lichess-api spec to v2.0.186
- Bump vendored lichess-api spec to v2.0.185
- **deps:** Bump sha2 (#106)
## [v0.2.6](https://github.com/obazin/litchee/releases/tag/v0.2.6) — 2026-12-04
Changes since [v0.2.5](https://github.com/obazin/litchee/releases/tag/v0.2.5).


### Features
- **release:** Run CI on the release tag before publishing
- **audit:** Fail CI when the audit does not pass
- Add `just audit`, a deterministic scored audit


### Fixes
- **database:** Prefix the explorer mode DTO with `Lichess`
- **deps:** Bump pin-project-lite 0.2.17 -> 0.2.19 (avoid yanked release) (#98)


### Refactor
- **error:** Move ApiErrorKind's display phrases into a label table
- Spell out abbreviated bindings and parameters


### Documentation
- **triage:** Adapt the Dependabot triage to up-to-date merges
- **audit:** Record the audit after the naming and prefix fixes
- **audit:** Record the baseline audit


### Dependencies & spec
- Bump vendored Lichess API spec to v2.0.183
- **deps:** Bump reference/lichess-api from 5146844 to c12cfff (#97)
## [v0.2.5](https://github.com/obazin/litchee/releases/tag/v0.2.5) — 2026-11-28
Changes since [v0.2.4](https://github.com/obazin/litchee/releases/tag/v0.2.4).


### Breaking changes
- **studies:** StudiesApi::list_metadata now takes a second `topics: Option<bool>` argument; pass `None` to keep the previous behaviour.


### Dependencies & spec
- Bump vendored Lichess API spec to v2.0.182
- **deps:** Bump the cargo-minor-patch group with 2 updates (#93)
- **deps:** Bump url from 2.5.8 to 2.5.9 (#91)
## [v0.2.4](https://github.com/obazin/litchee/releases/tag/v0.2.4) — 2026-11-20
Changes since [v0.2.3](https://github.com/obazin/litchee/releases/tag/v0.2.3).


### Breaking changes
- `MastersExplorerRequest::since` and `until` now take a
`&str` (`YYYY-MM`, or bare `YYYY`) instead of a `u16` year, following
the v4 explorer API. Replace `.since(1952)` with `.since("1952")`. Also,
`ExplorerMode` is now `#[non_exhaustive]` (it is decoded from responses),
so exhaustive matches on it need a wildcard arm.


### Features
- **opening-explorer:** Decode the month-by-month history
- **opening-explorer:** Typed error for a full player-indexing queue


### Fixes
- **http:** Keep the reason from text/plain error responses


### Documentation
- Note authenticated rate limits on users get_many


### Dependencies & spec
- Bump vendored lichess-api spec to v2.0.180
## [v0.2.3](https://github.com/obazin/litchee/releases/tag/v0.2.3) — 2026-11-14
Changes since [v0.2.2](https://github.com/obazin/litchee/releases/tag/v0.2.2).


### Breaking changes
- **client:** Reqwest gives no way to read a client's default headers
and a per-request header wins over them, so a User-Agent configured only
on a custom reqwest::Client is now replaced by litchee's (default
`litchee/<version>`). Set it with `LichessClientBuilder::user_agent`
instead.


### Features
- **server:** Add GET /api/version endpoint


### Fixes
- **deps:** Bump quinn-udp to 0.5.16 for RUSTSEC-2026-0538


### Documentation
- **users:** Autocomplete term now requires at least 4 characters
- **broadcasts:** Link the study:read scope on search
- **bulk-pairing:** Document {noMessage} message template value
- **broadcasts:** Note study:read scope now required for search


### Dependencies & spec
- Bump vendored lichess-api spec to bbbd115
- **deps:** Bump reference/lichess-api from `c1644a7` to `e599217` (#84)
- **reference:** Bump vendored lichess-api spec to upstream v2.0.178
- **deps:** Bump tokio from 1.53.3 to 1.54.1 in the cargo-minor-patch group (#78)
## [v0.2.2](https://github.com/obazin/litchee/releases/tag/v0.2.2) — 2026-10-25
Changes since [v0.2.1](https://github.com/obazin/litchee/releases/tag/v0.2.1).


### Fixes
- **deps:** Bump rustls-webpki and webpki-root-certs to patched versions (#74)


### Dependencies & spec
- **reference:** Bump vendored lichess-api spec to upstream fe249ff
- **deps:** Bump reference/lichess-api from `36d3afe` to `fedb6b8` (#73)
## [v0.2.1](https://github.com/obazin/litchee/releases/tag/v0.2.1) — 2026-10-17
Changes since [v0.2.0](https://github.com/obazin/litchee/releases/tag/v0.2.0).


### Fixes
- **deps:** Bump quinn-proto and rustls past RustSec advisories


### Dependencies & spec
- **deps:** Bump the cargo-minor-patch group across 1 directory with 3 updates
- **reference:** Bump vendored lichess-api spec to upstream 36d3afe
- **deps:** Bump tokio (#68)
## [v0.2.0](https://github.com/obazin/litchee/releases/tag/v0.2.0) — 2026-10-06
Changes since [v0.1.11](https://github.com/obazin/litchee/releases/tag/v0.1.11).


### Breaking changes
- LichessRatingHistoryEntry.name is now LichessRatingHistoryPerf instead of String.


### Fixes
- Satisfy clippy 1.99 assert_is_empty lint (#67)


### Dependencies & spec
- **deps:** Bump the cargo-minor-patch group with 2 updates (#63)
## [v0.1.11](https://github.com/obazin/litchee/releases/tag/v0.1.11) — 2026-09-23
Changes since [v0.1.10](https://github.com/obazin/litchee/releases/tag/v0.1.10).


### Breaking changes
- TeamsApi::members no longer takes a `full` argument and
now yields LichessTeamMember instead of LichessUser. Call


### Dependencies & spec
- Sync client with Lichess API v2.0.174 (#60)
- **deps:** Bump reqwest from 0.13.4 to 0.13.5 in the cargo-minor-patch group (#58)
- **deps:** Bump rustls 0.23.40 -> 0.23.45 (RUSTSEC-2026-0285) (#57)
- Sync Lichess API spec to v2.0.171 (add note:write OAuth scope) (#56)
- Sync Lichess API spec to v2.0.170 (external-engine bestmove note) (#55)
## [v0.1.10](https://github.com/obazin/litchee/releases/tag/v0.1.10) — 2026-09-05
Changes since [v0.1.9](https://github.com/obazin/litchee/releases/tag/v0.1.9).


### Dependencies & spec
- Sync Lichess API spec to v2.0.169
- **deps:** Bump chacha20 0.10.0 -> 0.10.2 (yanked release)
## [v0.1.9](https://github.com/obazin/litchee/releases/tag/v0.1.9) — 2026-08-26
Changes since [v0.1.8](https://github.com/obazin/litchee/releases/tag/v0.1.8).


### Fixes
- **deps:** Bump h2 to 0.4.16 to address RUSTSEC-2026-0258 (#48)


### Documentation
- Scope the 20-line function cap to src/ (#45)


### Dependencies & spec
- Sync Lichess API spec to v2.0.166 (drop BroadcastRoundInfo.createdAt/delay) (#50)
- Sync Lichess API spec to v2.0.165 (BroadcastRoundInfo.finished deprecated) (#49)
- **deps:** Bump the cargo-minor-patch group with 2 updates (#46)
## [v0.1.8](https://github.com/obazin/litchee/releases/tag/v0.1.8) — 2026-08-16
Changes since [v0.1.7](https://github.com/obazin/litchee/releases/tag/v0.1.7).


### Dependencies & spec
- Sync Lichess API spec to 2.0.163 (broadcast study:read auth) (#43)
- **deps:** Bump the cargo-minor-patch group with 2 updates (#42)
## [v0.1.7](https://github.com/obazin/litchee/releases/tag/v0.1.7) — 2026-08-10
Changes since [v0.1.6](https://github.com/obazin/litchee/releases/tag/v0.1.6).


### Documentation
- **teams:** Note the spec type mismatch on team update timestamps (#41)


### Dependencies & spec
- Sync client with Lichess API spec 2.0.162 (#40)
- Sync client to Lichess API spec 2.0.157 (#36)
- **deps:** Bump reference/lichess-api from 90055ff to 83a54ab (#38)
- **deps:** Bump reference/lichess-api from 572cea5 to 90055ff (#33)
- **deps:** Bump base64 from 0.22.1 to 0.23.0 (#34)
- Bump lichess-api submodule to 90055ff (spec 2.0.154) (#32)
- Bump lichess-api submodule to 572cea5 (#31)
- **deps:** Bump the cargo-minor-patch group with 6 updates (#30)
- **deps:** Bump tokio from 1.52.3 to 1.52.4 in the cargo-minor-patch group (#29)
## [v0.1.6](https://github.com/obazin/litchee/releases/tag/v0.1.6) — 2026-07-16
Changes since [v0.1.5](https://github.com/obazin/litchee/releases/tag/v0.1.5).


### Fixes
- **changelog:** Stop git-cliff dropping dependency and spec commits
- **ci:** Run audit job on stable so cargo-audit compiles (#28)


### Dependencies & spec
- Sync Lichess API spec to v2.0.153 (add bookmark game endpoint) (#27)
- Bump reference/lichess-api from `a0f82d0` to `3033570` (#25)
- Bump bytes from 1.12.0 to 1.12.1 in the cargo-minor-patch group (#26)
## [v0.1.5](https://github.com/obazin/litchee/releases/tag/v0.1.5) — 2026-07-14
Changes since [v0.1.4](https://github.com/obazin/litchee/releases/tag/v0.1.4).


### Features
- **users:** Fully model PerfStat stat aggregate and Activity categories
- **users:** Expose autocomplete exists and object response variants
- **broadcasts:** Type round customScoring as structured points
- **external-engine:** Type analyse work as LichessExternalEngineWork
- **swiss:** Model roundInterval sentinels via SwissRoundInterval enum
- **puzzles:** Expose nb param and full solve response for solve_batch


### Fixes
- **external-engine:** Drop non-spec defaultDepth registration field
- **challenges:** Make start_clocks token2 optional for AI games
- **studies:** Type import_pgn mode as a spec-accurate enum


### Performance
- **stream:** Parse NDJSON lines without a per-line allocation


### Refactor
- **challenges:** Type accept color param as LichessColor
- **opening-explorer:** Type variant param as LichessVariantKey
- **studies:** Type import/create params with existing enums
- **puzzles:** Type puzzle color param as LichessColor
- **users:** Flatten LichessLightUser into LichessUserStatus
- **http:** Centralize text/plain bodies behind ApiRequest::text_body
- Drop needless allocations and dedup autocomplete request build
- **broadcasts:** Model round custom-scoring as value types with append_pairs


### Documentation
- Correct dev-shell description (standalone fenix flake, not chess-flake)
## [v0.1.4](https://github.com/obazin/litchee/releases/tag/v0.1.4) — 2026-07-09
Changes since [v0.1.3](https://github.com/obazin/litchee/releases/tag/v0.1.3).


### Features
- **broadcasts:** Tiebreaks (array) and grouping (nested) tour fields
- Bulk-pairing and study create form fields
- **challenges:** Remaining accept/cancel/create/open params
- POST form fields for tournament joins and board seek
- **broadcasts:** List/filter params for official/top/by_user/my_rounds
- **teams:** List/filter params for members, requests, and tournaments
- List/filter params for users, account, and puzzles
- List/filter query params for tournaments, tablebase, bot, games
- Add PgnExportOptions to study and broadcast PGN exports
- **broadcasts:** Full create/update form parity for tours and rounds
- **swiss:** Entry conditions + full create/edit form parity
- **arena:** Entry conditions + full create/update form parity
- **tv:** Full parameter parity for tvChannelGames
- **bulk-pairing:** Full parameter parity for bulkPairingIdGamesGet
- **swiss:** Full parameter parity for gamesBySwiss
- **arena:** Full parameter parity for gamesByTournament
- **games:** Full game-export parameter parity via GameExportOptions
- **model:** Add GameExportOptions cross-cutting export params


### Fixes
- **challenges:** Send Accept: x-ndjson on the keepAliveStream challenge
- **challenges:** KeepAliveStream returns an NDJSON stream, not one JSON


### Refactor
- **broadcasts:** Split broadcasts.rs into an oauth-style folder
- **http:** Consolidate game-export Accept media types into shared consts
- **games:** Split games.rs into an oauth-style folder


### Documentation
- Point broadcast tournament PGN export to streaming endpoints
- Fix stale README broadcasts().official() example


### Dependencies & spec
- **spec:** Bump lichess-api submodule to v2.0.152 (a0f82d0)
- Bump rand from 0.10.1 to 0.10.2 in the cargo-minor-patch group (#21)
## [v0.1.3](https://github.com/obazin/litchee/releases/tag/v0.1.3) — 2026-07-08
Changes since [v0.1.2](https://github.com/obazin/litchee/releases/tag/v0.1.2).


### Features
- **opening-explorer:** Complete masters + player parameter parity via builders
- **opening-explorer:** Filter the Lichess games query by speed + rating
## [v0.1.2](https://github.com/obazin/litchee/releases/tag/v0.1.2) — 2026-07-02
Changes since [v0.1.1](https://github.com/obazin/litchee/releases/tag/v0.1.1).


### Fixes
- Bump anyhow to 1.0.103 to resolve RUSTSEC-2026-0190 (#18)


### Dependencies & spec
- Sync client with Lichess API 2.0.151 (#16)
- Bump reference/lichess-api from `0d11023` to `5ec6ce5` (#17)
## [v0.1.1](https://github.com/obazin/litchee/releases/tag/v0.1.1) — 2026-06-27
Changes since [v0.1.0](https://github.com/obazin/litchee/releases/tag/v0.1.0).


### Features
- **games:** Add nbMyTurn to account/playing response


### Fixes
- **ci:** Run the stable job on stable, not the toml-pinned MSRV
- Stop Dependabot from bumping dtolnay/rust-toolchain (our MSRV pin)


### Dependencies & spec
- Bump reference/lichess-api from `1e03c61` to `0d11023` (#12)
- Bump actions/checkout from 6 to 7 in the github-actions group (#13)
- Bump bytes from 1.11.1 to 1.12.0 in the cargo-minor-patch group (#14)
- Bump quinn-proto 0.11.14 -> 0.11.15 (RUSTSEC-2026-0185)
- Bump sha2 from 0.10.9 to 0.11.0 (#9)
- Bump reference/lichess-api from `f38daa5` to `1e03c61` (#6)
- Bump CodeQL action to v4 (Node 24, clears deprecation warnings)
## [v0.1.0](https://github.com/obazin/litchee/releases/tag/v0.1.0) — 2026-06-15


### Features
- Add opt-in retry of rate-limited (429) requests
- Make the NDJSON line cap configurable; document it as a DoS guard
- Add a read timeout to detect stalled connections
- Add HEAD /api/study/{id}.pgn study metadata endpoint


### Fixes
- Raise default read timeout to 5 minutes
- Bound the NDJSON line buffer to avoid unbounded growth
- Map SwissUnauthorisedEdit 401 to a specific error variant
- Redact team entry password from Debug output
- Percent-encode user-supplied URL path segments
- Redact external-engine secrets from Debug output
- Redact bearer token from client Debug output


### Performance
- Return a Display adapter from http::segment to avoid an allocation


### Refactor
- Redact secrets via a Secret newtype instead of per-struct Debug
- Flatten each API concern into a single module file


### Documentation
- Record cargo-public-api nightly requirement in the API-freeze playbook
- Refresh README and PKCE guide for the OAuth example and recent features
- Add end-to-end PKCE OAuth example
- Add API-freeze playbook toward 1.0 (todo.md)
- Note why numeric path params skip percent-encoding
- Warn that a non-TLS base URL transmits the token in cleartext
- Add beginner PKCE flow guide and link it from the README
- Point repository URL at obazin/litchee


### Dependencies & spec
- Vendor lichess-api spec as a submodule at latest upstream
- Bump CI toolchain, raise MSRV to 1.95, and satisfy clippy

