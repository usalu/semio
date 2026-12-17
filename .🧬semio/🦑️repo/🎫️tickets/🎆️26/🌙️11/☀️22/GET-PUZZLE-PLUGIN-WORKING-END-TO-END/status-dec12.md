# Puzzle plugin: status on 2026-12-12, 22:40

## Proven today
| What | Result | Log |
| --- | --- | --- |
| 2D router (funded diff), incl. refusal law | 17/17 | em12a-9 |
| 3D router, incl. refusal law | 21/21 | r3d12-3 |
| 5D router, incl. refusal law | 25/25 | r5d12-3 |
| 2D adapter, clone, close and export | 2/2, 5/5, 3/3 | sd12-5, sr12-8, sc12-10 |
| Retained package | lib 38, original-diagnostic 8, original-work-grant 5, same-source-receiving 7 | sc12 series |
| Funded slot list | 5/5 | m3d12-list-9 |
| Story type check (story2dboard) | 0 errors, was 13 | js12, Update 4 |

## Open
| What | State |
| --- | --- |
| Browser build (official) | crates split, all 2D crates under the limits, compile check clean (split13-chk3); one 5D test crate is 1 line over; official run still to do |
| Browser build (direct, ticket scripts) | compiling, brw13-build.log |
| 3D import below 8 ms per turn | fails: im12-3d-13 worst 12.02 ms wall, 11.93 ms CPU, so real work; four of the five slowest are turns 4766 to 4771 of 4781 |
| 5D import below 10 s | 10.37 s (im12-5d-1) |
| Funded edit types, not mounted | 2D 9 old + 22 uncompiled + 5 missing of 36; 3D 33 of 38, compiled, first test run m3d13-4 queued; 5D 35 of 41, 30 compiled and equal to cold (m5d12-3: 3 of 5 laws) |
| Refusal texts with ids and lists | needs new diagnostic variants, in work |
| Layout, idml, drawing, energy | libraries of all 9 affected crates compile; tests of both layout crates compile; tests of idml, drawing and 5 energy crates still to check (plug13-run2.sh) |
| Full native suites, browser checks, WASIp2 | not run on the current state; older results are stale |

## Not to forget at close
- 37 old build folders `~/semio/.cache/s/t-*` need a person to approve their deletion.
- `~/semio/.cache/b/r/m/cargo/home/config.toml` switches incremental builds off on this machine.
- The capacity reservation proposal in js-browser-dec12.md is not applied.
- After the browser build: rerun the actor typegen (icon name list changed in 🎟️rows-h-t).
- 📸️remodel: 🪙️params-2/🧳️parameter-leaf/🦀️.rs is compiled by no crate (found while checking RetainedDiagnosticSpec callers); belongs to the Remodel owner.
- Capacity double count (23:53): the warden adopted the browser build's cargo as `unadmitted-run` although its ancestor held a grant; 2246 MB were booked twice. Why the detector missed the grant is not proven. Fix draft, test and fixture are NOT applied (worker protocol: shared build code goes to the coordinator): `capacity-double-count-dec12.md`, `ready/covered-admission.*`.
- 2D `mod retained` gate removed again (product library needs the impl); 2D product library compiles without testkit: split13-lib2d, exit clean.

## 13 December, 00:55

- **Lock files:** the new dependency `semio-framework-value-paged-text` of the retained diagnostic crate was missing in 190 lock files; one line added to each. Cargo confirms 9 of 11 sampled workspaces, including all four Puzzle ones, the hub, Layout, IDML, the framework and the root. Energy and FEM fail for an older reason: 244 and 316 of their local packages list outdated dependencies. Refresh both after the browser build, then survey the rest.
- **Cleanup mistake:** `trim-superseded-units.py` removed 42.8 GB at 00:51 while builds ran and broke run m5d12-8 (E0463). A running build reads older units without touching them, so age is no protection. The script now refuses while any cargo or rustc runs. No other run shows missing units.
- **Diagnostics and lists:** live, tests green (38, 12, 5, 7 and 8). Not proven: the birth law of `RetainedFieldList`, and a byte-paged text view with a character across a page border.
- **3D:** 38 of 38 edit types, 84 cases equal to the cold path; 7 selection messages open.
- **3D import:** framework part of (b) type-checks in a copy; lands after the browser build.

## 13 December, 01:40

- **Browser build succeeded:** the first pass of brw13 linked the core at 01:35 (174,996,228 bytes, SHA-256 starts e0a25c91fe6c674c), 0 errors. Copy: `🗑️generated/core13/`. It mixes sources from before and after the diagnostic landing, so it serves the first browser checks; the final proof is the official build after the edit engines are mounted. The second pass was stopped on purpose.
- **Held changes are landing now:** message parts Detail/Number/take_into, import fix (b) with the stage census, corrected message texts in 2D and 3D.

## 13 December, 02:30

| Part | State | Evidence |
|---|---|---|
| 3D saving path | all 38 edit types, all messages; 9 of 9 tests, 84 cases compared verbatim with the cold path; not mounted yet | `m3d13-t17`, `run-each-test.sh` |
| 2D saving path | all 36 types; em12c-14: 0 differences in diff, inverse and verdict over 90 cases; messages and three turn errors fixed in m2d13s6 (type check ok), comparison em12c-15 queued | `em12c-14.log`, `ck13-9.log` |
| 5D saving path | all 41 types type-check; first full test m5d12-11 compiling | `ck5d13-2.log` |
| Message builder | Detail, Number, take_into live; suites 38/20/5/7; trap "unused builder cannot be dropped" proven, fix in progress | `diag15`, `diag16-3`, `diag17-1` |
| Pack encoder | scratch copy green, byte-identical; largest step 8000 rows 14.9 → 0.5 ms, one 5 MB text 31.6 → 1.8 ms; lands when m5d12-11 starts its tests | `seal14-8.log` |
| 3D import | still red: worst turn 13.0 ms (limit 8). The closing batches (max 0.115 ms) were NOT the cause; the slow turns are #4766–#4771 of 4781; im12-3d-15 names the sub-call | `im12-3d-14.log` |
| Browser core | 162 MB package valid; loads in Node: 2D board 180/179 with selection, 3D and 5D documents up to 2880 parts. No real browser page yet: needs the official package | `js12-chain-*.log` |
| Type checks of the story pages | 2D board, 2D, 3D, 5D: 0 errors | `js12-tsc-summary-1900.log` |
| Lock files | 162 refreshed (only local entries), 7 + 6 lack packages in the offline store | `lock-survey-dec13.md` |

Memory: wasm-bindgen needs more than 6.2 GB for this core, the official build reserves 2 GB (`bindgen-memory-dec13.md`, draft for the coordinator).

## 13 December, 04:10

**In the product and proven there:** packing (29/29 and 36/36 tests), message builder (38/21/5/7 tests, droppable fresh builders), import accounting.

**Proven in copies, landing script ready (`ready/land-all-dec13.sh`):**
- 3D: 11 of 11 tests on the shared index crate, 84 cases; mount proof with the real snapshot, mutation and diff (root struct is a stand-in); crate form compiles with and without tests; 211 KB and 214 KB of 262 KB. The round trip through the editor (`mount-3d/emission-test.rs`) is written, not compiled.
- Nine message parts: 22 tests; the mixed case is written, not run.

**Open:**
- 2D: em12c-15 had two causes (a ninth message part, a wrong comparison in one law), both changed; em12c-16 waits for the official build. Crate form not checked yet; about 252 KB of 262 KB. Own sorter next to the shared one: swap after landing.
- 5D: 37 of 41 edit types. m5d12-13: 85 of 118 cases; m5d12-14: 53 to 55 of 118 (new mistake: message list without space). Causes found by reading: reserve turn of a list counted as a push; fixes not run. The last 4 types are written, not compiled (35 cases).
- 3D import: worst turn 9.04 ms (limit 8), before 13.02. Six turns at the end, about 6.3 ms each in the maintenance step; the stage isn't named yet, measuring point ready.
- Official browser build: first run failed (memory guard ended `framework-rs:generate` twice), second run compiles the core.
- No real browser page seen yet. WASIp2, full native suites and other plugins not rerun on the current state.
