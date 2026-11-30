# Audit A20: Worker Feedback Wave 6 (blockers after 2026-11-28 19:30)

Read-only audit by lane A20 (wave 1127, wave 6 inventory). Nothing was built, tested, landed or changed. Data as of the latest coordination entry read: 11/29 16:03 (`coordination.md:563`, H267 launch). Landing data as of `landings.md:9894` (15:25).

## Conventions

- `T/` = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/`, `W/` = `T/wave-1127/`.
- `coordination.md:N` = `W/coordination.md` line N; `landings.md:N` = `T/landings.md` line N; `A12` = `W/audit-A12-closeout-inventory.md` (rows keep A12's ids R1..R5, e.g. `2.3`).
- Status legend: **LIVE** (landing record named), **STAGED-READY** (stage exists, not landed, typecheck or proof stated), **STAGED-RED** (stage exists, red or NOT READY), **IN-LANE** (running now: H260-H266, plus H267 launched 16:03), **HELD**, **USER-ACTION**, **NOT-STARTED** (no lane and no landing record).

## 1. Where the worker write-ups come from

No standalone worker feedback files exist in the places the brief names. Checked and found empty of worker write-ups:

- `W/proposal-review-worker-speedups*.md` (R1..R5): the reviews are the coordinator's summaries. Their "sources" headers name no paths. R3 says "five worker write-ups (GIS goal, hub/wasm journeys, generation3d, a ticket's 10 proposals, a 2-day lane report)" and R5 says "nine worker write-ups" at 19:30. The originals are not in the repo or the store.
- Ticket folders dated 26/11/24-26/11/29 with worker, fleet, provision or blocker names (`FLEET-MEMORY-WATCHDOG-ADMISSION-AND-UNIT-CARVING`, `PROVISION-MAC-WORKER-G1-M14/M15/M16`, `KEEP-THE-BUILD-AGENT-READY-WORKER-ALIVE-WITHOUT-WATCHDOG-KILLS`, `KEEP-GENERATED-FOLDERS-LOCAL-AND-CACHE-CLEANUP-WORKER-OWNED`, `FLEET-MONITORING-...`): no file newer than 11/28 19:30 except `PROVISION-MAC-WORKER-G1-M16/📓️enrollment.md` and its `🎫️ticket.json`, which hold provisioning notes, not blockers.
- `✍️notes/` (last change 2026-08-22) and `💡️ideas/repo.md` (2026-07-31) under `.🧬semio/🦑️repo`: no file changed after 19:30 on 11/28.
- `S/origins/g1-m01..m16/`: machine telemetry only (`ready.json`, `refused.json`, `ready-log-*.txt`, `service-failure-*.txt`, `collect-result-*.json`). The newest `service-failure` file is 11/28 17:41 and is a stack trace. No feedback notes.
- `W/findings-*.md`: all dated before 11/28 (findings-H7..H83, 11/27).

Where the post-19:30 worker-reported blockers actually sit:

- Worker-authored write-ups: `W/handover-open-steps.md:31` (lane RCF, blocker found on g1-m15 at 20:50 on 11/28) and `W/result-H202.md:40` (m04 rustup pin, "the actual current blocker of m04").
- Written rules: `W/brief-lane-rules.md:44` makes worker-reported blockers "the acceptance list"; a blocker closes only when `S/origins/<origin>/...` or `repo fleet status --json` no longer shows it.
- Worker observations recorded by the coordinator in `W/coordination.md` from line 297 (19:45, wave 5 review) to line 563 (16:03). This is where most post-19:30 worker blockers are written down.

## 2. Table: wave 1-5 blockers not LIVE in A12, plus new ones

| # | Blocker | Source | Status | Evidence | Suggested lane if NOT-STARTED |
|---|---|---|---|---|---|
| W1 | Split the 230 MB wasm into stable framework and thin plugin (R1 1.2) | `W/proposal-review-worker-speedups.md` 1.2 (A12 1.2) | NOT-STARTED | No lane or landing; `coordination.md` has no match | Product lane: framework/plugin wasm split |
| W2 | Fail-fast harness for full-app mount tests (R1 1.4) | R1 1.4 (A12 1.4) | NOT-STARTED | Only `landings.md:8251` mentions a mount task, unrelated | Test-harness lane |
| W3 | Browser matrix as a maintained parallel suite (R1 1.5) | R1 1.5 (A12 1.5) | NOT-STARTED | No record | Test-harness lane |
| W4 | Defender exclusion on m05, needs elevation (R1 1.8b) | `W/audit-A7-open.md:135`; `coordination.md:453` (H240) | USER-ACTION | Still open at 12:47 per the 19:45-onward notes; m05 "lagging" | none (user elevation) |
| W5 | Host-wide cache budget, one LRU across purposes (R2 2.2) | R2 2.2 (A12 2.2); `design-H93-host-cache-budget.md` | IN-LANE | H219 capacity/ownership READY 09:10 (`coordination.md:436`), held 14:10 (`coordination.md:541`); H262 "H219 chain" in lane | none |
| W6 | Line-level debug info only for test builds, test-profile line tables (R2 2.3, R5 5.11) | R2 2.3; R5 5.11 | STAGED-READY | H90 in batch H227+H218, typecheck OK 14:50 (`coordination.md:549`), queued behind the train (`coordination.md:545`); not in `landings.md` | none (land the batch) |
| W7 | Preflight from build-telemetry peaks, before a 2-hour build (R2 2.4; H98 wiring of R3 3.8) | R2 2.4; R3 3.8 | STAGED-READY | H98 in the same batch as W6 (typecheck OK 14:50); wiring was open in `result-H98.md:41` | none (land the batch) |
| W8 | Monitor and estimator failures fail open; failure-class registry, `repo doctor failures` (R2 2.5, 2.10) | R2 2.5, 2.10; A12 | STAGED-READY | H91 DONE 19:30 staged (`coordination.md:192`); no `landings.md` record | none (land the stage) |
| W9 | Only affected tests for agents, import-graph selection (R2 2.7) | R2 2.7 (A12 2.7) | STAGED-RED | H199/H212/H228 NOT READY (`coordination.md:360`, `:396`, `:427`) | Restage declared-runner + affected-test selection as one stage on live |
| W10 | Fleet by default for `repo typecheck` and single-crate `repo cargo` (R2 2.8; R5 "no worker route for cargo") | R2 2.8 (A12 2.8); `coordination.md:365` | STAGED-READY | H220 typecheck RED 10:31 (`coordination.md:480`), typecheck and cargo repaired by H247 13:20 (`coordination.md:526`), queued (`coordination.md:545`) | none (land H220 after the batch) |
| W11 | Generated folders deleted only by ticket close; `🗑️generated` owned by the ticket (R2 2.9a, R5 6) | R2 2.9a; R5 6 | NOT-STARTED | H199 dropped its hygiene half (A12 2.9a); H238 disk sweep (`landings.md:9878`) covers only disk-low idle output, not ticket-close ownership | Hygiene lane: ticket close owns `🗑️generated` |
| W12 | One heavy build per ticket (per-ticket build lease) (R2 2.9b) | R2 2.9b (A12) | STAGED-RED | `result-H92.md:13-14`; H92 never landed (`landings.md` has no H92) | none (restage with W9) |
| W13 | Seal the whole graph read; plans stop restarting on edits (R3 3.1b) | R3 3.1b; `coordination.md:203-204`, `:364` | HELD | H84 held until seal; H241 whole-graph read memory rule LIVE 12:40 (`landings.md:9876`); speed still open, see N10 | none (H266 in lane) |
| W14 | Resident incremental graph, per-owner publication (R3 3.1c) | R3 3.1c; `W/design-H102-incremental-graph-publication.md` | NOT-STARTED | Design exists (`design-H102-...md`, 11/27); no stage, no landing | Graph lane: implement H102 design as a stage |
| W15 | Sealed, gated tool snapshot (`repo` tool runs from a fixed copy) (R3 3.2, R5 3 and 5.3) | R3 3.2; R5 3 | STAGED-READY | H94 DONE 19:50, `SP/H94/stage-H94`, land check green (`coordination.md:195`); no `landings.md` record | none (landing only) |
| W16 | Smaller portable build units; host-probing scripts removed (R3 3.4) | R3 3.4 (A12 3.4) | STAGED-RED | `T/🧰️scripts/H99`: 297 of 381 build scripts not portable; not run end to end (`result-H99.md:40-41`) | Restage H99 after the H218 batch |
| W17 | Self-repairing cache: verify on read, quarantine, `doctor --repair` (R3 3.7) | R3 3.7 (A12 3.7) | STAGED-READY | H100 in the H218 batch, typecheck OK 14:50 (`coordination.md:549`); queued | none (land the batch) |
| W18 | Native test layer, record and replay browser probes, selectors by schema id (R3 3.10c, R5 5.15) | R3 3.10c; R5 5.15 | NOT-STARTED | No record for record/replay or selectors; typed panics LIVE (`landings.md:9676`), compile stall watchdog LIVE (`landings.md:9845`), neither is record/replay | Browser-probe lane: record and replay plugin calls |
| W19 | Declared file claims and per-agent output dir (R3 3.11b) | R3 3.11b (A12 3.11b) | NOT-STARTED | No lane or record | Coordination lane: claims in the store, per-agent output dir |
| W20 | One capacity model; split the 96 GiB cache image; recompile alarm (R4 4.3b) | R4 4.3b (A12); `coordination.md:241` | IN-LANE | H113/H122 chain rebuilt as H219; H262 "H219 chain" running | none |
| W21 | Tests assert what they observed; fewer, larger test binaries (R4 4.6, H116/H119) | R4 4.6 (A12 4.6); `coordination.md:263` | STAGED-RED | `result-H116.md:7`, `:25` (21 flagged files not run); H128 census: 269 red of 537 raw reds (`coordination.md:269`) | Restage H116/H119 with the test-runner lane |
| W22 | One declaration for both sides of a saved-data format; grant and record codecs (R4 4.11a, R5 5.16) | R4 4.11a; R5 5.16; `W/handover-grant-codec.md` | STAGED-READY | RCF stage "ready to land", gate check pending (`W/handover-open-steps.md:1`); blocked by N1 | none (blocked, see N1) |
| W23 | Speed-floor benchmark for a real plugin's first open; speed limits as tests (R4 4.11b, R5 5.13) | R4 4.11b; R5 5.13; `W/handover-open-steps.md` | STAGED-READY | Stage proven on g1-m15 11/11 (`handover-open-steps.md:20`); the Rust probe never compiled; blocked by N1 | none (blocked, see N1) |
| W24 | Declared runner per suite; file-first tests as the default loop (R5 1, H176/H191/H212/H228) | R5 1 (A12 5.1); `result-H199.md:6` | STAGED-RED | H191 NOT READY (`coordination.md:360`); H228 NOT READY (`coordination.md:427`); H212 restage verdicts pending | Restage H228 stage-1 (33 explicit exceptions) on live |
| W25 | Planner memory model; plan service on larger machines (R5 4, H178/H185) | R5 4 (A12 5.4) | STAGED-READY | Plan service wiring LIVE in H172 s4 09:22 (`coordination.md:446`, `landings.md:9852`); memory model H185 READY 22:00 (`coordination.md:311`), typecheck never run (`result-H185.md:22`) | none (land H185 after the batch) |
| W26 | Cache images at most 32 GiB; owner and age policy; eviction counts every unit of a live lane (R5 6, H180) | R5 6 (A12 5.6) | STAGED-RED | H197 NOT READY, never ran (`result-H197.md:1`); caps LIVE (H34/H47/H66, `landings.md:9315-9375`); 55 GiB Rust image still not reclaimed (`coordination.md:437`) | Restage H180 after H219 ownership |
| W27 | Deadlock-free memory accounting; bounded waits naming the holder; reclaim on death; one queue command (R5 7, H181/H185) | R5 7 (A12 5.7) | STAGED-READY | H181 superseded by H185 (`coordination.md:311`); H185 typecheck never run | none (land H185) |
| W28 | Two agents building the same target compile once (R5 9, H183) | R5 9 (A12 5.9) | STAGED-READY | `SP/H183/stage-1` DONE 20:15 (`coordination.md:300`); typecheck never run (`result-H183.md:41`) | none (typecheck, then land) |
| W29 | Per-call trace, record and replay in a second engine, typed handles, native browser stalls (R5 15) | R5 15 (A12 5.15) | NOT-STARTED | Typed panics LIVE (`landings.md:9676`), stall watchdog LIVE (`landings.md:9845`); the trace and replay parts have no record | Side lane: per-call trace and replay |
| W30 | Re-measure the shared compiled-unit store after the refill (R2 2.1 part) | R2 2.1 (A12 2.1) | NOT-STARTED | No re-measure record | Measurement lane |
| W31 | API changes all-or-nothing; dependents gate for shared Rust crates (R5 2, H177) | R5 2 (A12 5.2) | LIVE | Stages 1-2 landed 06:02 (`landings.md` "Rust change gate", 9818/9821, H210 train); A12 had STAGED-READY | - |
| W32 | Prevent build-graph cycles; narrow declared outputs; complete preparation steps (R5 5, H179) | R5 5 (A12 5.5) | LIVE | Landed 06:02 `stage-H179`, "wired into repo preflight" (`landings.md:9815-9816`) | - |
| W33 | Edit-time checks: Cargo.lock, derive setting, 80 % warning, unit ceiling (R5 10, H184) | R5 10 (A12 5.10 HELD) | LIVE | `stage-A` landed 06:13 (`landings.md:9824-9825`), "Edit-time checks: Cargo.lock, derive setting, unit ceiling" | - |

Counts for the W rows (33): LIVE 3 (W31, W32, W33); NOT-STARTED 9 (W1, W2, W3, W11, W14, W18, W19, W29, W30); USER-ACTION 1 (W4); IN-LANE 2 (W5, W20); HELD 1 (W13); STAGED-READY 11 (W6, W7, W8, W10, W15, W17, W22, W23, W25, W27, W28; W22 and W23 are blocked by N1); STAGED-RED 6 (W9, W12, W16, W21, W24, W26). Check: 3 + 9 + 1 + 2 + 1 + 11 + 6 = 33.

## 3. Table: new worker-reported blockers after 2026-11-28 19:30

| # | Blocker | Source | Status | Evidence | Suggested lane if NOT-STARTED |
|---|---|---|---|---|---|
| N1 | Native plugin-host build refused: `semio-plugin-interpreter` exceeds its source boundary, 21 of 32 files, 263281 of 262144 bytes; every native build of the host refused, speed floor and RCF stage Rust check cannot run (found on g1-m15 at 20:50) | `W/handover-open-steps.md:31-36` | NOT-STARTED | No split record; "interpreter" appears in `landings.md` only as old test text; no coordination entry about the crate | Product lane: split `semio-plugin-interpreter` under its boundary (raising the ceiling is not allowed per the handover) |
| N2 | m04 rustup 1.29.2 vs pin 1.29.0; m04 tools stage failed (tools 4/5, attempts 26, failed 13) | `W/result-H202.md:40`; `coordination.md:414` | STAGED-READY | Stage replaced by `SP/H247/rustup-1` and `rustup-2`, READY 11:56 (`coordination.md:497`); queued (`coordination.md:545`); image LIVE 11:50 (`landings.md:9867`) | none (land rustup-1, rustup-2) |
| N3 | Worker disks: m02 3.5 GiB refuses `disk-unfit`; m12 ticket output growing; m07 leaked 56 GiB image from our own H197/H219 test | `coordination.md:452`; `:556-557` | IN-LANE | H238 disk-low sweep LIVE 12:52 (`landings.md:9878`); H243 `repo fleet collect` LIVE 15:01 (`landings.md:9887`); leaked image not found, open-ticket output kept (`coordination.md:556-557`); H264 collect gaps | none |
| N4 | m01 waiting on a macOS consent prompt for the Documents folder; m16 down and shares a host name with m06; m05 Defender exclusion | `coordination.md:453` (H240) | USER-ACTION | Offline alert with cause class LIVE 15:09 (`landings.md:9890`); m01 and m16 back 12:47 without user action (`coordination.md:518`); m05 Defender still a user step (W4) | none (user) |
| N5 | Cache role never restarts when its own code lands; SIGTERM not bounded; stale lock costs a retry | `coordination.md:458` (10:02) | LIVE | H244 LIVE 12:14: bounded shutdown, stale-code doctor finding (`landings.md:9869-9870`); cache median 0.21 s after (`coordination.md:512`) | - |
| N6 | Content store answers 507 "retention full"; stores full again at 13:15 (host CAS 91.8 GB at cap) | `coordination.md:423` (08:40), `:524` (13:15), `:536` | IN-LANE | Retention refusal fixed by H234 LIVE 09:08 (`landings.md:9843`); stores full again, H253 "relieve, evict instead of refuse" REFUSED 15:10 on rebase (`coordination.md:559`); H261 repair partner | none |
| N7 | Scheduler and worker admissions disagree: undeclared 2048 MB unit on a 256 MB probe; memory refusals 3,614 of 4,834; warden guard/danger 33-88 % of the day; one refusal cool-down stops every request | `coordination.md:550-551` (H256, 14:53) | IN-LANE | H256 NOT READY 15:10 (`coordination.md:555`); H263 need-based gate admission continues it | none |
| N8 | Gates run on the coordinator when no fleet worker takes them (suite and test runs "no fleet worker: infrastructure"; typecheck budget expired at 842 s) | `coordination.md:492-493`, `:527`, `:532`, `:543` | IN-LANE | First gate fully served by the fleet only at 09:17 (`coordination.md:444`); recurrence 11:40-14:30 on the coordinator; H265 worker readiness per worker | none |
| N9 | `repo fleet collect` gaps: dry run on a worker frees 0 B for the 56 GiB image; unit-cache refuses dry runs; open-ticket output kept | `coordination.md:556-557` (15:14, 15:20) | IN-LANE | H259 gap-closing stage, H264 "collect gaps" running | none |
| N10 | Whole-graph read too slow: first wave 2,682 s (H230, parent over grant 6,887 MB), H230 retired after 5 h with no generation; read 70770 still in first wave at 3 h 14 min | `coordination.md:494`, `:518`, `:551`, `:561` | IN-LANE | H241 memory rule LIVE 12:40 (`landings.md:9876`), H242 adaptive wave LIVE 10:35 and 12:30 (`landings.md:9863-9872`); read speed open, H266 | none |
| N11 | No idle worker for 30 min; fleet "no-idle-machine / queue-timeout" blocks proofs; 15:47 fleet: ready 9, running 4, backoff 2 | `coordination.md:330`, `:328`, `:561` | IN-LANE | H265 worker readiness per worker; H196 and H197 retired for this reason | none |
| N12 | H203 worker slices red: `replica-behind` TS2322 on worker typecheck, s2 suite run failed without a named test | `coordination.md:388-389` (07:00) | LIVE | `SP/H203/s3` LANDED 09:15 on four workers (`coordination.md:444`, `landings.md:9849`) | - |
| N13 | Land gate on the coordinator with no lending worker; admission test cannot get a grant; test-file table outage refused all fleet test runs 20:50 | `coordination.md:304`, `:307` | LIVE | H232 gate-needs LIVE 08:37 (`landings.md:9837`), H229 s2 admission by present facts LIVE 08:48 (`landings.md:9840`), fleet served the gate 09:17 | - |
| N14 | Compiler trees waiting at the broker killed as hung (stall watchdog) | `coordination.md:404` (H226) | LIVE | `stage-H226` LANDED 09:12 (`landings.md:9846`) | - |
| N15 | Land overlay lacks `.devcontainer` and tool pin files, four overlay ENOENT reds on the rustup stage | `coordination.md:437` (09:10), `:422` | STAGED-READY | Rustup stage split into `rustup-1` (READY 11:56) and `rustup-2` (after rustup-1), `coordination.md:497`; queued | none (land with N2) |
| N16 | A worker-side `pkill -f` on the wrong pattern killed live roles (incident 00:05) | `coordination.md:319` (00:10) | LIVE | Rule recorded in coordination 00:10 (no landing needed, closed) | - |

Counts for the N rows: LIVE 5 (N5, N12, N13, N14, N16), STAGED-READY 2 (N2, N15), NOT-STARTED 1 (N1), USER-ACTION 1 (N4), IN-LANE 7 (N3, N6, N7, N8, N9, N10, N11). Total 16.

Totals for this audit: 49 rows (33 wave 1-5, 16 new). LIVE 8, STAGED-READY 13 (incl. W22, W23 blocked by N1), STAGED-RED 6, IN-LANE 9 (W5, W20, N3, N6, N7, N8, N9, N10, N11), HELD 1, USER-ACTION 2, NOT-STARTED 10 (W1, W2, W3, W11, W14, W18, W19, W29, W30, N1).

Note on H267 (launched 16:03, `coordination.md:563`): coordinator disk 147 GiB to 82 GiB since 13:55, swap 20/21.5 GB. It is not part of the H260-H266 list but touches W26 and N3/N6; counted under IN-LANE for N6 and W26 in spirit.

## 4. Sources disagree or are missing

- Review-5 "sources" column names no paths; the nine wave-5 write-ups cannot be located (section 1).
- W25: `coordination.md:446` says "plan service wiring" landed in s4 09:22, `coordination.md:311` says the plan memory model is still staged. Reported as partial.
- W11: H199's hygiene half was dropped (`result-H199.md:24`), and H238 sweeps only disk-low idle output, so ticket-close ownership has no record.
- N10: A12 said graph reads were LIVE at 3.1a; the 70770 read at 3 h 14 min (`coordination.md:561`) contradicts a speed claim. Speed is treated as open.

## 5. NOT-STARTED blockers ranked by development time they cost

1. N1 `semio-plugin-interpreter` over its source boundary. Every native build of the plugin host is refused, so the speed floor cannot be measured and the RCF stage (record codecs, W22, W23) cannot pass its Rust check. Cost: one crate split, then the whole first-open chain (W22, W23) lands. Largest blast radius of any open item.
2. W14 resident incremental graph, per-owner publication. Every read still walks the graph; N10 shows the cost (2 h to 3 h first waves). Design exists (`design-H102-incremental-graph-publication.md`); needs an implementation stage. Effort not estimated here.
3. W1 wasm 230 MB split (framework vs thin plugin). Affects every plugin build and replication, large product and build-graph work.
4. W18 native test layer with record and replay of browser probes and journey selectors. Large test-infrastructure work.
5. W29 per-call trace, record and replay in a second engine, typed handles, native browser stalls. Largest product-side scope, mostly out of the fleet's own path.
6. W19 declared file claims and per-agent output dir. Medium: lanes collide on shared files; touches the coordination model.
7. W2 fail-fast harness for full-app mount tests. Medium.
8. W3 browser matrix as a maintained parallel suite. Medium.
9. W11 ticket close owns `🗑️generated`. Small to medium; disk pressure already partly handled by H238.
10. W30 re-measure the compiled-unit store after refill. Small measurement task.

Lane suggestions for the top three (for the coordinator, not started): N1 as a crate split stage on the plugin host; W14 as an implementation of `design-H102`; W1 as a separate product ticket.
