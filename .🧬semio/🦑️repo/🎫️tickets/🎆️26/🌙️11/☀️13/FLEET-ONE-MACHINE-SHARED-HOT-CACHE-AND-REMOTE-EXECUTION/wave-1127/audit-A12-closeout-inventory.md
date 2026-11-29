# 🧾 Audit A12: Wave 1127 Close-Out Inventory of Worker Feedback

Read-only audit by lane A12 (wave 1127). Written by reading only; nothing was built, tested, landed or changed.
Data as of the latest coordination entry read: 11/29 05:50 (`coordination.md:374`).

## Conventions

- `T/` = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/`
- `W/` = `T/wave-1127/`. File references like `landings.md:9536` are `T/landings.md`; `coordination.md:167` is `W/coordination.md`.
- `SP` = `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad` (table rows use `SP/...`; lists 1 and 2 give full paths).
- Review files: R1 = `proposal-review-worker-speedups.md` (9 points), R2 = `-2.md` (10), R3 = `-3.md` (12 themes), R4 = `-4.md` (11), R5 = `-5.md` (16).
- Landing rule: LIVE needs a landing record in `landings.md` or a coordination line saying it landed. A result file saying "ready" is never LIVE.

## State legend

- **LIVE**: landed, with the record named.
- **STAGED-READY**: stage exists, not landed. The typecheck status per its owner is given.
- **STAGED-RED/STALE**: stage exists, not landed, with a red, stale base, or unfinished proof.
- **HELD**: deliberately not landed (reason given).
- **DESIGN-ONLY**: design or prototype, no stage for landing.
- **NOT-STARTED**: no lane or no record.
- **USER-ACTION**: needs a person.

## R1: proposal-review-worker-speedups.md

| # | Point | Lane(s) | State | Evidence |
|---|---|---|---|---|
| 1.1 | Agents seed shared cache from fleet before compiling | H73 | LIVE | `landings.md:9536-9537` (13:00 slot); `coordination.md:167` (13:45) |
| 1.2 | Split 230 MB wasm into stable framework and thin plugin | none | NOT-STARTED | `R1:8` says follow-up ticket; no lane found in `coordination.md` |
| 1.3 | Land a changeset only once it compiles | H74 | LIVE | `landings.md:9564-9565` (`repo land`, 14:02); `coordination.md:168` (mandatory from 14:10) |
| 1.4 | Fail-fast harness for full-app mount tests | none | NOT-STARTED | `R1:10` follow-up; no lane found |
| 1.5 | Browser matrix as maintained parallel suite | none | NOT-STARTED | `R1:11` follow-up. `landings.md:9640` "FAIL-FAST-MATRIX: Play Forms" is one target, not this item |
| 1.6 | Command latency and round-trip budget laws | H75 | LIVE | `landings.md:9510-9511` (12:00 slot); `coordination.md:153`; `result-H75.md` items 1-2 |
| 1.7 | Permanent diagnostics typed and gated, no `[DEBUG]` survives | H75 | LIVE | `landings.md:9510-9511` (`SEMIO_DIAGNOSTICS`, no-debug-line law); `result-H75.md` items 3-4 |
| 1.8a | Windows native-setup fixes | H7, H51, H58, H65 | LIVE | `landings.md:9170`, `9425`, `9445`, `9473` |
| 1.8b | Defender exclusion on m05 (needs elevation) | USER | USER-ACTION | `audit-A7-open.md:135` (U-4); `HANDOVER-1127.md:51` |
| 1.9 | Stopping one task never kills unrelated cargo; no orphans | H76 (with H70, H88) | LIVE | `landings.md:9577-9579` (12:00 slot); `landings.md:9507-9508` (H70, 12:00); `landings.md:9590-9594` (H88, 16:03 and 16:13); `coordination.md:172` |

## R2: proposal-review-worker-speedups-2.md

| # | Point | Lane(s) | State | Evidence |
|---|---|---|---|---|
| 2.1 | One shared store of compiled units (re-measure after refill open) | H73, H81 | LIVE | `landings.md:9537`, `9533` (H81 key change). Re-measure after refill: no record (NOT-STARTED part) |
| 2.2 | One host-wide cache budget, LRU across purposes | H93 (design); impl. see 4.3b | DESIGN-ONLY | `W/design-H93-host-cache-budget.md`; `coordination.md:184` (allocator prototype, 500-case oracle match) |
| 2.3 | Line-level debug info only for test builds | H90 | STAGED-READY | `result-H90.md:3` (stage path); typecheck green after restage per `coordination.md:249` (06:20 11/28). Sources: `result-H90.md` header says "nothing landed", "behind seal read" |
| 2.4 | Preflight from build-telemetry peaks before a 2-hour build | H90 (part), H98 | STAGED-RED/STALE | `result-H98.md:41` (wiring not written, taxonomy admission not run); H90 memory part see 2.3 |
| 2.5 | Monitor and estimator failures fail open (audit and law) | H91 (part) | STAGED-READY | `result-H91.md:45` (typecheck 0 errors, 80 s on coordinator overlay); `result-H91.md:3` (one base stale, needs `--rebase`; lands after seal) |
| 2.6 | Atomic multi-file landings once they compile | H74 (proof landing H88) | LIVE | `landings.md:9564-9565`; `landings.md:9590-9594` (H88). Sources disagree: `R2:12` says H88 proof landing pending; `coordination.md:176` says H88 landed 16:03 and 16:13 |
| 2.7 | Only affected tests for agents, import-graph selection | H92 (part) | STAGED-RED/STALE | `result-H199.md:7` (`SP/H199/stage-H92` NOT READY: main test 23/5 vs live 25/3). Successor `result-H212.md:5` verdicts still pending |
| 2.8 | Fleet by default for typecheck and single-crate cargo | none (follow-up) | NOT-STARTED | `R2:14` follow-up after seal. Partial LIVE offload exists for units and tests: `landings.md:9284`, `9367`, `9407`, `9704-9705` |
| 2.9a | Generated folders deleted only by ticket close (closed tickets only) | H92 (part) | STAGED-RED/STALE | `result-H199.md:24`: ticket-hygiene half DROPPED; says a live local-outputs worker covers it, but no landing entry located in `landings.md` |
| 2.9b | One heavy build per ticket (per-ticket build lease) | H92 (part) | STAGED-RED/STALE | `result-H92.md:13-14` (lease in stage); same stage as 2.7, not landed |
| 2.9c | Idle 🗑️generated sweep on workers | H28 | LIVE | `landings.md:9257` |
| 2.10 | Failure-class registry, `repo doctor failures` summary | H91 | STAGED-READY | `result-H91.md:3-18`; typecheck 0 errors per `result-H91.md:45`; lands after seal |

## R3: proposal-review-worker-speedups-3.md (themes)

| # | Point | Lane(s) | State | Evidence |
|---|---|---|---|---|
| 3.1a | Graph reads overlay-fast, latency and budgets | H38, H43, H56, H60, H61, H75 | LIVE | `landings.md:9321` (H38), `9384` (H43), `9420` (H56), `9510` (H75) |
| 3.1b | Seal the whole graph read; plans stop restarting on edits | H84 | HELD | Read 10 never sealed (`coordination.md:203-204`, 21:00 11/28). New read 05:40 11/29 on current code (`coordination.md:364`). Held until seal |
| 3.1c | Resident incremental graph, per-owner publication | none | NOT-STARTED | `R3:9` "follow-up design lane after seal"; no lane found |
| 3.2 | `repo` tool runs from a sealed, gated snapshot | H94 | STAGED-READY | `result-H94.md` (land check: typecheck 9 s, tests passed, exit 0); `coordination.md:195` (19:50). Stage: `SP/H94/stage-H94`; landing only |
| 3.3a | Shared tree always compiles; multi-file atomic | H74 | LIVE | See 1.3 (`landings.md:9564-9565`) |
| 3.3b | Builds read a consistent source snapshot; broken-crates board | H95 (via H114 stage-A) | LIVE | `landings.md:9698-9699` (`stage-H114`, 16:09); `coordination.md:261` (stage-A = H114+H95); `coordination.md:296` names "H124 stage-A (16:09)". Sources disagree: `result-H95.md` still says "staged, not landed" |
| 3.4 | Smaller portable build units; host-probing scripts removed; unit limits | H99 | STAGED-RED/STALE | `result-H99.md:40-41`: not run end to end; landing needs post-seal slot |
| 3.5 | Machine scheduler by measured peak, pause not cancel, continuous cleanup | H13, H31, H46, H57, H82 | LIVE | `landings.md:9173`, `9292`, `9403`, `9449`, `9530` (admission, backfill, priority, image guard). Measured-peak audit: see 2.4 |
| 3.6a | Progress rate and ETA everywhere; compact verdict JSON | H96 | LIVE | `landings.md:9683` (12:10 11/28, rollback `stage-20261128T111022-497e5b`); `landings.md:9685` |
| 3.6b | Cross-agent test-result cache keyed by input digest (verdict-reuse) | H96 | STAGED-READY | `coordination.md:188` (18:55: staged `T/🧰️scripts/H96/land.tgz`); typecheck not stated. Not in the 12:10 file list at `landings.md:9683`. Sources disagree |
| 3.7 | Self-repairing cache: verify on read, quarantine, `doctor --repair` | H100 | STAGED-RED/STALE | `result-H100.md:42`: typecheck red on a pre-existing live error |
| 3.8 | Generated files scheduled first; preflight in seconds | H98 (H179 part) | STAGED-RED/STALE | `result-H98.md:32`, `:41` (wiring not written, admission not run). H179 graph laws: see 5.5 |
| 3.9 | Stale builds refused at activation | side session | LIVE | `landings.md:9707-9708` (18:14 11/28, `stage-sources`, "Activation Refuses Stale Plugin Modules") |
| 3.10a | Typed wasm guest panics | side session | LIVE | `landings.md:9676-9677` (04:40, `stage-panic`); `landings.md:9679-9680` (vectors) |
| 3.10b | Private dev server per agent | side session | LIVE | `landings.md:9667-9668` (04:06, journeys target only; the full per-agent server is not evidenced) |
| 3.10c | Native test layer, record and replay browser probes, journey selectors by schema id | none | NOT-STARTED | No landing record for the record/replay or selector parts |
| 3.11a | Build queue with ETA and duplicate-rebuild merging | H96 (queue-view), H33 | LIVE | `landings.md:9683` (queue-view); `landings.md:9318-9319` (H33 flight dedupe) |
| 3.11b | Declared file claims and per-agent output dir | none | NOT-STARTED | No lane or landing record found |
| 3.11c | Rotate agents before huge context | coordinator practice | LIVE | `coordination.md:267` (retired at 243k, 14:25 11/28); `coordination.md:315` (266k) |
| 3.12 | Faults explain themselves | H71 | LIVE | `landings.md:9517-9521` (fault detail). Failure registry: see 2.10 |

## R4: proposal-review-worker-speedups-4.md

| # | Point | Lane(s) | State | Evidence |
|---|---|---|---|---|
| 4.1 | Plan one target at a time; service shares reads; renew connections | H112, H201 | LIVE | `landings.md:9773-9774` (03:11, H201 header "renewed links"); `coordination.md:343`. Sources disagree on hour: `coordination.md:341` says "LANDED H112 02:11 (stage-20261129T021121-b9f7e9)"; the standalone line after `coordination.md:341` reads "H112 LIVE 03:12" |
| 4.2a | Versioned machine-wide grant records; unknown versions counted | H110 | LIVE | `coordination.md:220` (02:00 11/29, edited live without `repo land`, called a violation). No landing record |
| 4.2b | Command tests ignore grant format sidecars | H111 | LIVE | `landings.md:9658-9659` (02:20); `landings.md:9719-9720` (19:46) |
| 4.3a | Hard caps on disk images, automatic cleanup | H34, H41, H47, H66, H202 | LIVE | `landings.md:9315`, `9353`, `9375`, `9479`; image-need `landings.md:9797-9798` (05:30 11/29) |
| 4.3b | One capacity model; split the 96 GiB cache image; recompile alarm | H113, H122 | STAGED-RED/STALE | `coordination.md:241` (H113 land check: 9 overlay failures); `result-H122.md:4` (H122 builds on `stage-H113`); `result-H122.md:52` (NOT ready as is) |
| 4.4 | Continuous fleet check; limits warned at 85 % | H114 | LIVE | `landings.md:9698-9699` (16:09 `stage-H114`); `coordination.md:235` |
| 4.5 | One shared repo daemon per machine; stuck-operation watchdog | H115 | LIVE | `landings.md:9661-9662` (03:04, `stage-h115`, machine-daemon core and watchdog). Daemon server and Rust MCP parts not in that record |
| 4.6 | Tests assert what they observed; fewer, larger test binaries | H116, H119 | STAGED-RED/STALE | `result-H116.md:7` (stage after land check, not run); `result-H116.md:25` (21 flagged files not run). H119 census at `coordination.md:263` |
| 4.7 | No anonymous kills | H70, H76, H88 | LIVE | `landings.md:9507`, `9577`, `9590` |
| 4.8 | Long runs survive tooling edits | H103 s1, H80 | LIVE | `landings.md:9637`, `9652` (H103 per-owner edge validity); `coordination.md:207` (H103 s1 live 21:09); `landings.md:9544-9549` and `coordination.md:170` (H80) |
| 4.9 | Compound point: atomic edits, affected tests, typed errors, fleet default, ticket close, capacity check, self-repairing cache | split | see rows 2.6-2.10, 3.7, 4.4 | Each part has its own row above; no separate row |
| 4.10 | Stale-build detection, native fault replay, typed panics, private dev server | split | see rows 3.9, 3.10a-c | No separate row |
| 4.11a | Save/load contract checks from one declaration | side session (grant codec) | STAGED-READY | `handover-grant-codec.md:1` (`stage-grant-record`, ticket GENERATED-RECORD-CODECS); typecheck not stated; no landing record |
| 4.11b | Speed-floor benchmark for a real plugin's first open | none | NOT-STARTED | No landing record in `landings.md`. Side-session claim in `R5:19` is not evidenced here |

## R5: proposal-review-worker-speedups-5.md

| # | Point | Lane(s) | State | Evidence |
|---|---|---|---|---|
| 5.1 | File-by-file tests as the default loop; declared runner per suite | H176, H191, H199, H212 | STAGED-RED/STALE | `result-H199.md:6` (`SP/H191/stage-1` NOT READY: runner law test no verdict); `result-H176.md:1-2`, `:32` (never run). H212 restage verdicts pending (`result-H212.md:5`) |
| 5.2 | API changes atomic; dependents gate for shared Rust crates | H177 | STAGED-READY | `result-H213.md:2-3` (stage-1 and stage-2 cumulative typecheck PASS on g1-m07, 76.5 s). `result-H213.md:4`: stage-3b NOT READY |
| 5.3 | Fixed, tested copy of the repo tool | H94 | STAGED-READY | Same as 3.2 |
| 5.4 | Planner memory model; plan service on larger machines | H178 (with H165, H141, H151) | STAGED-RED/STALE | `result-H178.md:1`: must rebase onto H172 s4 (H188 s10) and land after H165 |
| 5.5 | Prevent graph cycles; narrow outputs; complete preparation steps | H179 | STAGED-READY | `result-H213.md:1` (`SP/H179/stage-A` typecheck PASS g1-m07, 70.6 s); land-gate wiring still open (`coordination.md:308`) |
| 5.6 | Cache images at most 32 GiB; owner and age policy; eviction counts live lanes | H180 (with H122, H175, H187, H193, H197) | STAGED-RED/STALE | `result-H197.md:1`, `:13`: NOT READY, never ran (no idle worker in 45 min) |
| 5.7 | Deadlock-free memory accounting; bounded waits; reclaim; one queue command | H181, H185 | STAGED-READY | `result-H185.md:1` (stage ready, supersedes H181). Typecheck never run: `result-H185.md:22` |
| 5.8 | Watchers and replica stop walking caches and ticket output | H182, H186, H192 | LIVE | `landings.md:9761-9763` (02:02, `stage-H192-1`, watch policy). Stage-2 (status and doctor wiring) STAGED-READY per `coordination.md:322` and `coordination.md:372` |
| 5.9 | Second agent waits for the first build; unit store shared across lanes | H183 | STAGED-READY | `result-H183.md:1` (`SP/H183/stage-1`, rebase applied). Typecheck never run: `result-H183.md:41` |
| 5.10 | Edit-time checks: Cargo.lock, 80 % warning, derive setting, unit ceiling | H184 | HELD | `result-H213.md:5` (`SP/H184/stage-A` TS side PASS g1-m07). Rust derive never compiled, no worker route for `repo cargo` (`coordination.md:365`) |
| 5.11 | Test-crate link memory as repo setting | H90 | STAGED-READY | Same stage as 2.3. Slim shared test harness: product work, NOT-STARTED |
| 5.12 | Hand agents over at about 400k tokens | coordinator practice | LIVE | `coordination.md:267`, `:315` (lanes retired at 243k and 266k) |
| 5.13 | Speed limits as tests; function names in prototype builds; fast probe failure | side session | NOT-STARTED | No landing record; `R5:19` claims live in `repo bench`/CI, not evidenced in `landings.md` |
| 5.14 | Dev servers that cannot go stale | side session | LIVE | `landings.md:9707-9708` (stale-module refusal). Exclusive port claim not evidenced |
| 5.15 | Per-call trace, record and replay, typed handles, native browser stalls | side session | NOT-STARTED | No landing record for these parts (typed panics are 3.10a) |
| 5.16 | One declaration for both sides of a saved-data format | side session | STAGED-READY | Same as 4.11a (`handover-grant-codec.md:1`) |

## Lists

### (1) Stage paths named READY with no landing record

Owner lane and last known verdict. "Verdict" is the most recent line in the cited source.

- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H90/stage-H90 | H90 | typecheck green after restage (`coordination.md:249`, 06:20 11/28); "behind seal read"
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H91/stage | H91 | typecheck 0 errors, 80 s on coordinator overlay (`result-H91.md:45`); lands after seal, needs `--rebase`
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H94/stage-H94 | H94 | land check passed incl. typecheck and tests (`result-H94.md`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H96/land (`T/🧰️scripts/H96/land.tgz`) | H96 | verdict-reuse part; typecheck not stated (`coordination.md:188`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H176/stage-1 | H176 | never run (`result-H176.md:1`, `:32`); superseded, see (2)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H176/stage-2 | H176 | never run; gate pending (`result-H176.md:2`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H177/stage-1 | H177 | cumulative typecheck PASS g1-m07 with stage-2 (`result-H213.md:2`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H177/stage-2 | H177 | cumulative typecheck PASS g1-m07 (`result-H213.md:3`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H178/stage | H178 | must rebase onto H172 s4 first (`result-H178.md:1`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H179/stage-A | H179 | typecheck PASS g1-m07 70.6 s (`result-H213.md:1`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H180/stage-H180 | H180 | "ready", not proven on a worker (`result-H180.md:1`); superseded, see (2)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H181/stage | H181 | superseded by H185 (see 2)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H183/stage-1 | H183 | typecheck never run (`result-H183.md:41`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H185/stage | H185 | typecheck never run (`result-H185.md:22`); supersedes H181
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H192/stage-2 | H192 | READY, closure check disjoint (`coordination.md:372`, `:366`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H144/stage-1 | H144 | READY, cumulative land typecheck on coordinator 05:39 (`coordination.md:366`); two tests dropped
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H144/stage-2 | H144 | READY, same check (`coordination.md:366`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H148/stage-1 | H148 | READY, receipt test unproven (`coordination.md:366`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H145/stage-3 | H145 | READY-unproven by code reading (`coordination.md:330`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H162/stage-3 | H162 | READY-unproven by code reading, stale `.DS_Store` (`coordination.md:330`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H164/stage-4 | H164 | READY-unproven by code reading (`coordination.md:330`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H184/stage-A | H184 | TS side PASS g1-m07; Rust derive unproven; HELD (`result-H213.md:5`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H203/s2 | H203 | typechecked on workers (`coordination.md:352`); held out of batch bY, shares `policy.json` with H175 (`coordination.md:355`); "HOLD UNTIL SEAL" (`read-closure-intersection.md:2`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H203/s3 | H203 | typechecked on workers (`coordination.md:352`); "SAFE NOW" (`read-closure-intersection.md:1`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H203/s4 | H203 | typechecked on workers, lands alone after s3 (`coordination.md:352`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H203/stage-H175 | H203 | typechecked on workers (`coordination.md:352`); "HOLD UNTIL SEAL" (`read-closure-intersection.md:2`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H203/s6 | H203 | READY after H144/stage-1 (`coordination.md:339`); conflicts with H196 verdict on the same lane's s6 lineage (see sources note)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H205/stage | H205 | READY (`coordination.md:348`), then RED 05:37 on one suites test (`coordination.md:370`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H206/stage-rustup | H206 | RED 05:45: overlay ENOENT gaps (`coordination.md:369`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H206/stage-image-refusal | H206 | HELD until lifted as a trio with H216 (`coordination.md:374`); H210 did not add it at 05:50
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H216/stage | H216 | typecheck PASS on g1-m15 with the series live (`result-H216.md:1`); not landed; batch decision open (see 3)

Named NOT READY (listed for completeness, not landing candidates as they stand):

- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H191/stage-1 | H191 | NOT READY (`result-H199.md:6`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H199/stage-H92 | H199 | NOT READY (`result-H199.md:7`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H199/stage-2 | H199 | NOT READY (`result-H199.md:8`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H197/stage-H180 | H197 | NOT READY, never ran (`result-H197.md:1`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H196/s6 | H196 | NOT READY (`coordination.md:332`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H177/stage-3b | H177 | NOT READY, 6 errors with H172 s2-s4 (`result-H213.md:4`)

### (2) Stages named superseded or obsolete

- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H176/stage-1 -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H191/stage-1 (`result-H191.md:1`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H181/stage -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H185/stage (`coordination.md:311`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H182/stage-1 -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H186/stage-1 -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H192 stages (`coordination.md:312`, `:322`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H186/stage-1 -> H192 typefix and stage-1 (LIVE 01:56 and 02:02) (`coordination.md:322`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H187/stage-H180 -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H193/stage-H180 -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H197/stage-H180 (`coordination.md:328`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H180/stage-H180 -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H197/stage-H180 (`coordination.md:328`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H189/s6 -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H196/s6 (`coordination.md:332`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H198/stage-m04 -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H202/stage-image-need (LIVE 05:30, `landings.md:9797-9798`) (`coordination.md:340`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H113/stage-H113 -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H122/stage-H122 (`result-H122.md:4`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H169/stage -> h169r (LIVE 01:03, `landings.md:9750`); do not land the old stage (`coordination.md:316`, `:322`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H172/s2 -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H194/s2 (`coordination.md:326`); H194/s2 later restaged by H203 (`coordination.md:339`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H193/stage-H180 -> H197 (see above)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H175/stage -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H203/stage-H175 (`coordination.md:339`, `:302`, `:292`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H170/stage and H173/stage -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H175/stage (`coordination.md:302`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H160/stage-cooldown and H160/stage-worker -> H167 stage-admission and stage-worker (`coordination.md:291`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H146/stage-offload -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H159/stage-1 (`coordination.md:285`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H171/stage-1 -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H214/s1 (LIVE 05:47, `landings.md:9800-9801`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H148/stage-2 and stage-3 -> H162 stage-1..4 (`coordination.md:291`-`:292`; `landings.md:9752-9753` stage-4 LIVE 01:22)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H131/stage-H112 -> H201/stage-H112 (LIVE 03:11); /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H131/stage-H92 -> H199/stage-H92 -> H212 restage (`coordination.md:272`, `:360`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H141/stage -> H151/stage (`coordination.md:275`; LIVE 03:15 via H201/stage-H151)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H150/stage -> H156/stage (`coordination.md:285`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H152/stage-1 -> H163/stage-1 (`coordination.md:282`)
- /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H142/stage (slice 2) -> H169/stage (`coordination.md:290`), itself superseded by h169r

### (3) Open USER actions

- m01 login and m09 provisioning, `hostname apply` on coordinator, m08, m10, m13, m14 (duplicate LocalHostName): `HANDOVER-1127.md:51`; `audit-A7-open.md:132-133`. Status not re-verified since 11/27.
- m08 fseventsd restart or host cleanup needs sudo: `audit-A7-open.md:134`.
- m05 Windows Defender exclusion `C:\semio` (ready child boot about 12 min): `audit-A7-open.md:135`; `R1:14` (Defender step stays USER).
- m04 dev workstation: a puzzle agent's ~6 GB jobs queued ahead of the m04 tools stage; the agent may not end them: `audit-A7-open.md:136`.
- Owner of the 09:38-09:45 storage edits to confirm test tmp checkout use: `audit-A7-open.md:137`.
- Optional Docker and Zotero data: `audit-A7-open.md:138`.
- Stale `landing.lock.remote-execution` (H62, 10:00) left for the coordinator: `audit-A7-open.md:139`. Not re-verified.
- Decision: H216 restaged as one cumulative stage together with the H206 refusal, or accept the risk that the batch lands the refusal alone without H216 (`coordination.md:374`, 05:50 11/29).
- Decision: the leftover cumulative batch bZ (pid 96814, H175, s2, s3, H209) still gating; handed to H210 (`coordination.md:371`); still gating per `coordination.md:363`. Not resolved in the sources read.

## Sources disagree (summary)

- H112 landing time: `coordination.md:341` says 02:11 with id `stage-20261129T021121-b9f7e9`; `landings.md:9773-9774` records 03:11; `coordination.md:343` says 03:11. Hour mismatch. Row 4.1 uses the landings record.
- H198 `stage-owners`: `coordination.md:341` says 02:18; `landings.md:9779-9780` says 03:18.
- H204: `coordination.md:345` says 02:42; `coordination.md:347` and `landings.md:9782-9783` say 03:42.
- H88: review `R2:12` says proof landing pending; `coordination.md:176` and `landings.md:9590-9594` say landed 16:03 and 16:13.
- H95: `result-H95.md` header says staged, not landed; `coordination.md:261` and `:296` say stage-A (H114+H95) landed 16:09.
- H96: `coordination.md:188` (18:55) says staged with verdict-reuse; `landings.md:9683` (12:10) shows landed without that file set.
- H110: counted LIVE from `coordination.md:220` alone; no landing record. The coordinator called the live edit a violation.
- H203 `s6` versus H196 `s6`: `coordination.md:339` says READY (after H144/stage-1); `coordination.md:332` says SP/H196/s6 supersedes SP/H189/s6 and is NOT READY. Not reconciled in the sources.
- Hour-offset note: the coordinator wrote that some lanes logged times an hour off (`coordination.md:359`, "Real clock 05:03"). Use records and rollback ids, not clock text.

## Totals

Counts per state across all review-point rows (R1 to R5; 72 rows, of which 2 are split references 4.9 and 4.10 with no state of their own):

| State | Rows |
|---|---|
| LIVE | 31 |
| STAGED-READY | 13 |
| STAGED-RED/STALE | 12 |
| HELD | 2 |
| DESIGN-ONLY | 1 |
| NOT-STARTED | 10 |
| USER-ACTION | 1 |
| split reference (no state) | 2 |

Counts are per row. Compound review points are split into sub-rows where states differ, so the totals describe sub-points, not the original 58 bullet points (R1 9, R2 10, R3 12, R4 11, R5 16).
