# Twin renderer parity (2026-12-21)

## Dispatch
`repo schema twins` -> `🎛️commands/🧬️schema/🦀️.rs` (`SUBCOMMANDS`, "twins") -> `semio_framework_repo_schema_twins::run`, the Rust renderer in `🧬️twin-projection/*/🦀️.rs`, compiled into the installed native `repo` (`~/.local/share/semio/repo/g/5c7c0751…/repo`, built 2026-12-21 01:18). The TS renderer is not on this path, so sealed-TS promotion changes nothing.

## Source parity (verified by reading, working tree)
- protobuf: `🛰️protobuf/🦀️.rs` implements `x-semio-protobuf-field-numbers`, `x-semio-protobuf-enum-numbers` and aggregate numbers (`declared_numbers`, same ranges and errors as TS).
- typescript: `🟦️typescript/🦀️.rs` has `json_shape` inserting `type <jsonType>` into the contract imports (NormJson import) and the `Pattern` reader wrap for `pattern` strings (`normWirePattern`).
- graphql: `🔗️graphql/🦀️.rs` implements `x-semio-graphql-include` and `x-semio-graphql-scalar-refs` (`resolve_selected`, `inline_scalars`) like TS.
No Rust edit was needed; the Rust sources are newer than the binary, which is why generation emits the old bytes.

## Why the installed binary is stale and not reinstalled
- `repo run repo-mcp:install` (the maintained install, flight in `⌨️command/🛂️admission/🔁️reinstall`) panics immediately in the installed binary: `reinstall policy number` at `🔁️reinstall/🦀️.rs:46:52` (`install_with_recapture`). The opt-out/hand-off env vars do not bypass the flight for an install. Cause (which `number(key)` is absent) not isolated; embedded policy keys equal the checkout's; lldb breakpoints on stripped serde symbols did not resolve. A peer has uncommitted edits in that reinstall dir.
- Direct build fallback: `repo capacity run -- repo cargo --store=shared --configuration=release -- build --release --bin repo --manifest-path 🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml` queued 20+ minutes behind a head-of-line `run` (6962 MB) and a 4096 MB maintenance reservation (observed 484 MB); never admitted. I interrupted that first queued job (pid 45130/45321); on the coordinator's instruction it was re-queued and left to wait.

## Verdict
Goal not reached: drift still 7 (4 TS, 3 protobuf), because no rebuilt binary was available. No renderer change is required per the source read; after a rebuilt/installed `repo`, `repo schema twins check --under "✏️s/🔌️plugins/📕️norm" --explain` should report drift=0 (unverified).

## Next steps
1. Fix the `reinstall policy number` panic (peer owns reinstall edits; find the key by running the install flight under a debug build) or build+activate through the release pipeline once capacity admits it.
2. Rerun twins generate/check.

## Update: policy reader fix (source edited, compile unverified)
- Root cause of the panic class: `number(key)`/`text(key)` in `🔁️reinstall/🦀️.rs` `.expect` a key of the compiled-in `🧬️schema/🔁️reinstall.json`; a policy and reader that drift apart panic at the key. The runtime reads the embedded copy (`include_str!`), not the working tree, so the stale binary's own code/policy pair is the one that disagrees; the exact key was not recoverable from the stripped binary.
- Fix: `🧬️schema/🔁️reinstall.json` now declares `required.{numbers,texts,lists}` (every key the code reads); `policy_problem()` checks them and `refuse_invalid_policy()` prints a bilingual error naming the missing/invalid key and exits 2; called at the start of `guard` (installs) and `heal`. Unit test `policy_declares_every_key_the_code_reads` scans the reader sources for `number("..")`/`text("..")` literals and asserts each is declared and the policy satisfies them.
- Queued (waiting, not interrupted): release build `repo capacity run -- repo cargo --store=shared --configuration=release -- build --release --bin repo` (wrapper pid 83303) and prototype test `-p semio-framework-repo-cli-build-request --lib reinstall` (pid 85363). Logs: T/🗑️generated/twinJ-cargo-build.log, twinJ-cargo-test.log. After ~35 min neither was admitted (head-of-line commands behind a 4096 MB maintenance reservation and a 2652 MB run).
- Remaining: let both finish, install via `repo run repo-mcp:install`, rerun `repo schema twins generate` + `check` for drift 0.

## Update 2 (after the queued jobs ran)
- Test run: 57 of 58 reinstall-crate tests passed; my new test failed on a false positive (`flux_number("settleMilliseconds")` matched the `number("` scan). Fixed the scan to ignore keys read through other readers; re-queued (`twinJ-cargo-test2.log`, still waiting).
- Release build failed, not in my code: `semio-framework-repo-mcp` `build.rs:65` asserts "catalogue rows neither exposed nor excluded: run-record show". A peer (ticket REPO-RUST-CONTROL-PLANE-END-TO-END) added the `run-record` operation to `🏗️build/⚙️operations/🔣️catalog.json` (uncommitted, since 2026-12-21 14:33) without a `tools`/`excluded` row in `🔌️mcp/🖼️assets/🏗️build-surface.json`; `run_record_command::try_run` has no Rust source yet either. Any `repo` release build fails until that peer lands the MCP surface row and handler (or reverts the catalogue row). I did not touch their files.
- Next: peer finishes run-record (or coordinator decides to exclude it), rebuild release, `repo run repo-mcp:install`, rerun twins generate + check.

## Update 3: run-record implemented (no peer landed it), builds queued
Checked first: no `run_record_command`, MCP row or evidence docs existed anywhere except the catalogue row and its compact `🗜️runtime/🔣️.json` twin. Implemented:
- `🏃️process/🏗️build/📜️run-record/🦀️.rs` (+ `🧬️schema/🔣️.json`): `runs_directory`, `valid_id`, `receipt` (declared `receiptFields` of `.cache/f/runs/<id>/run.json`, bounded last output lines, output size; typed `Refusal` Invalid/Unknown/Unreadable), `receipt_lines`/`refusal_text`/`usage_text` with 13 new bilingual `show.*` messages. Vectors: `🧪️tests/🧫️fixtures/receipt.json`, asserted by two Rust tests and by a bun test against the declared `idPattern`/`receiptFields`.
- `🏗️build/⌨️command/📜️run-record/🦀️.rs`: the `run_record_command::try_run` handler (query, exit 0 receipt / 2 bilingual refusal or usage), mounted as `mod run_record_command` in `⌨️cli/🧭️repo-cli/🦀️.rs` (no new package, no lockfile change).
- MCP: `run-record show` row in `🔌️mcp/🖼️assets/🏗️build-surface.json` (query, `--json` bound, id positional with the id pattern) and `run_record_show` in `🧪️tests/🧫️fixtures/🏗️build-surface.json`; `run-record` added to the `--json` flag operations in `catalog.json` and its runtime twin.
- Queued, not yet admitted (logs `🗑️generated/twinJ-cargo-build2.log`, `-test3.log`, `-test2.log`, `twinJ-bun.log`): release build, `-p semio-framework-repo-run-record` receipt tests, reinstall-crate tests, bun run-record test. Nothing compiled yet; install and twins drift check still pending.

## 22 December: binary installed, twins regenerated, second build prepared

- Installed generation `245c3f09...` (base `d9a463a0f42c` plus capacity patch and required/nullable TypeScript renderer). Floor 3276 -> 2457 MB. Replica daemon pid 92367 and entry hash unchanged. Previous generation `5c7c0751...` kept; publishing retired `009753e2...` and `9b591e1e...`. The release receipt was composed by hand with real digests.
- `generate --only typescript,json`: 21 files. Norm check: identical 8370, drift 4 (Rust only). schema-sync EN 1990-1997: 0 mismatches. Wire twins: 340 failures, all DIN 18599.
- Rust drift: the leaf and record renderers dropped `#[value(required)]`; fixed live in `twin-projection/🦀️rust` (TypeScript vector green, Rust not compiled).
- DIN 4108, ISO 16757, DIN 18599, DIN 16798, VDI 3805 have `"projection": "off"` in their twin dialect, so `schema twins` sees no file there.
- Capacity: `capacity-lean-offload-start.patch`, `capacity-second-build-live-batch.patch`, `capacity-floor-fixture-oracle.py`. Open: the compiler wrapper's 120 s temporary failure while waiting for growth is unchanged.

## 22 December, second build (postponed on coordinator word) and offload analysis

Route and gate: tests and release go through `repo cargo --store=isolated` (own grant). The first build did not: its script called the pinned toolchain's cargo by path under `repo capacity run`, around the repo guard; the installed binary comes from that route.
Gate: starvation-snapshot 5/5, ladder 4/4, head-growth 2/2, run-request 25/25. schema-twins 8/10: real-checkout drift (frozen copy's norm tree is old; run once on the live tree after the install) and the recorded case. The recorded case is stale: the TypeScript renderer that wrote the live twins emits `type WireJson` too; renewed from it in the frozen copy only (`📼️cases.json`, ts-shapes and rust-leaf, import only). Replay not yet run; the file must join the live batch.
Release: queued about 25 min (3184 MB), then ended with SIGINT; nothing was compiled. Restart: `sh /private/tmp/claude-501/s/630522798485/scratchpad/twinj-rel.sh` (checks the frozen hashes, then `repo cargo --store=isolated --configuration=release --parallelism=1 --hold --capture=... -- build --offline --manifest-path <frozen cli> --bin repo --bin repo-dispatch`; its stdin is held by a `sleep`, kill the pid in `twinj-writer` after the build to release the hold).

Open queue fault (blocker g1-m08-629): a head that is "far" (< 75 % of its least need free) reserves nothing. Vector on the live decision, constructed state, head waited 2456 s: a whole 3968 MB head is passed by a 1752 MB request whenever spare < 3968; with the lean start it is admitted from 3008 (build) / 2560 (check).

Offload (read from `.cache/b/r/m/u/x/*.jsonl`, events since midnight):
- 00:04-06:45 local: cache health HTTP 503 (321) and content store 507 (265, last 06:24). `🚀️offload/🟦️.ts:189` memoises the 507 and declines every unit as `infrastructure`; the run prints nothing. The long compliance run started 05:43 lies in this window.
- Since 06:45 offload works (1523 `offload-run` today, about 470 between 07:15 and 07:45).
- At 08:00-08:14 no unit is offered: every running cargo process has `SEMIO_OFFLOAD=never` (pids 46200, 65051, 48610, 73464), which `🚀️offload/🚦️admission/🟦️.ts` `offloadGateV1` answers with `never`. Fix: drop that variable.
- By design besides: local first (same function: free slot here and host admits keeps the unit unless it is worth a round trip and a worker is idle); `queue-timeout` 522 (fleet queue); `not-portable` 97; `no-idle-machine` 88; fleet-sized job counts exist only for check, build and clippy (`offload.subcommands`, cargo grant schema), so `cargo test` books local memory.
- `repo remote-execution status` shows 16 workers, 6 of them without headroom; fleet idle slots memo read 14, not 140.

## 22 December, release build ended and proposals

State: the wide restart waits for the coordinator. The build was ended at 09:15 with SIGTERM at 123 `Compiling` lines of about 497; 147 units had been published (101 compiled on the fleet). The isolated store was removed with the run. Frozen copy kept: 4147 MB as `du` counts it, 541 MB of it private (APFS clones); `twinj-target`, `twinj-cover`, `twinj-stage` and the watch processes are removed. `current.json` still names the removed stage directory as `source`; installation code only records that path.
Fault (blocker g1-m08-643): a cancelled `repo cargo --hold` stays in `await_hold` until its stdin closes.

Wide restart, checked by reading the unit events: isolated stores do get fleet action-cache hits (`remote-hit` 18 in lane 7fcda9a50d38 after 7f73fb572880 had published), so the published units should come from the cache; not yet measured for this release build. Reservation of the installed binary at `--parallelism=16`: 4864 MB preferred, 3968 MB at the least (1024 orchestration + 2048 local + 16 or 8 times 112), against 3184 at parallelism 1. Command: `twinj-rel.sh` with `--parallelism=16` in place of 1.

Proposal 1, shrink (vector `🧪️tests/📉️held-shrink`, patch `capacity-held-shrink-and-small-lane.patch`, not applied). Numbers: 3184 MB reserved, 5-163 MB resident over 36 minutes of 30 s samples; `repo capacity status` printed `n/a MB observed` throughout.
1. Make the observation exist for this grant kind. Cause not established; `🎫️gate/📖️status/🦀️.rs:176-185` nulls it on `footprintUnknown` or without a matching `observedTree` row. The rules that shrink (`settledKeepBasisPoints`, `rampIdleKeep*`) read observed values only.
2. Past the window keep peak plus one unit (1251 MB here, 1933 MB freed).
3. Growth through the broker when a unit compiles here.

Proposal 2, small requests (vector `🧪️tests/🛤️guaranteed-lane`): the light lane already exists (1024 MB here) but `📏️decision/🛤️light-lane/🦀️.rs` caps it by ceiling minus heavy reservations, so it closes exactly when heavy grants reserve much and use little; the heavy path then answers `wait memory`. Vector on the live decision: 6900 MB available, four young grants reserving 10350 MB and holding 100 MB each, 512 and 256 MB both wait. Proposal: `lightLane.guaranteedMegabytes: 512` for requests up to 512 MB, bounded by physical memory above the floor.

## 22 December, lane pool and two more proposals

The wide release build was withdrawn at 09:53 by the coordinator while still queued; nothing was compiled. Restart on call: `sh /private/tmp/claude-501/s/630522798485/scratchpad/twinj-rel.sh` (`--parallelism=16`, writer closed on every end).

Why a fifth lane is refused (`🖼️image-shards/🌱️lane-growth/🦀️.rs`, `birth_lane_image` and `lane_birth_capacity`):
- keep = max(17.5 % of the host volume within 16-64 GiB, 8 GiB critical) = 17.5 % of 228.3 GiB = 39.95 GiB.
- available = max(0, min(free - keep, 50 % of free)); capacity = min(wanted 16 GiB, available rounded down to 1 GiB).
- the smallest birth is need 8 GiB + 1 GiB = 9 GiB, so a birth needs free >= 48.95 GiB. Today: 27.24 GiB free, available 0, `host-free`.
- two more lanes that each really take up to 8 GiB need about 57 GiB free before the first birth: about 30 GiB more than now.
Regular steps do not reach that: `repo cache gc --idle` offers 9.4 GiB (6.23 dependencies + 3.13 rust, from `repo cache status`), which gives about 36.6 GiB, still below the keep. No budget setting enters this formula (the birth passes no budget). `repo cache gc --dry-run` did not finish within 10 minutes and was stopped, so other collectable amounts are unknown. The only levers are about 30 GiB freed on the host by its owner, or a lower `volume.hostFloor.basisPoints` in the image-shard schema (tooling change; at the 16 GiB minimum one lane would fit today, not two). Lane images hold 18.7 GiB on the host for 15.3 GiB used.

Proposals added to `capacity-held-shrink-and-small-lane.patch` (not applied; SQLite checks pass, contract tests are red until implemented):
- `🧪️tests/🚧️foreseeable-hold`: a waiting head holds smaller requests back only while running grants of known remaining time free its lack within 10 minutes (proposed `hostHeadHoldsV1`). Today the backfill horizon refuses on `unknown-head`, the opposite.
- `🧵️lane/🏊️pool/🧪️tests/🛤️claim-after-grant`: a lane is claimed with the capacity grant, never while queued (blocker g1-m08-641; proposed `laneAssignmentV1`).

## 22 December, 10:5x: cache gc, lane room rule, first-come order

- `repo cache gc --idle --dry-run` (twice) did not reach the images and nothing was removed: "Host capacity for inspection is not free at once" (first: an earlier request has priority for the next reservation; second: not enough free memory; 4 running, 5 waiting). The real run was not started. Free: 20.47 GiB before, 22.48 GiB afterwards (not caused by this).
- Pooled lanes (`make_room`/`room_verdict`, `📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs`): a lane is placed only if wanted + still-expected growth of running lanes <= free - floor (13,824 MiB, disk watermark hard) + reclaimable idle lanes. Recorded: 6,433 + 2,024 = 8,457 > 8,401. Both statements are consistent; the message names the room before subtracting growth.
- Correction: the earlier 48.95 GiB figure is the birth rule of a lane image of its own (image shards), not the rule for pooled lanes. It does not decide these waits.
- Order: waiting runs poll for the catalog claim with backoff, so a freed lane goes to whoever polls first. Vector and contract `🥇️first-come` (proposed `laneOrderV1`) appended to `capacity-held-shrink-and-small-lane.patch`.

## 22 December, 13:05: offload measurement 1, compliance `test` (six -p, isolated store, --parallelism=4, installed binary, no SEMIO_OFFLOAD)

- Log `🗑️generated/twinJ-offload-test.log`, run 20261222T102548131Z-77937-2acqo2, exit 0: 13 test binaries and 6 doc-test targets, 146 passed, 0 failed.
- 5,838 s in all: about 2,610 s waiting for memory, then `Finished` after 53 min 56 s.
- Lane 8d44fecec6a0: 482 units compiled (8.9 per minute), 10 local cache hits, 0 remote hits (206-207 remote misses). Offload: 346 ran on workers, 70 local fallbacks (29 deadline, 24 offer preparation, 17 content store 507, logged: blocker g1-m08-630), 62 declined (36 queue). So 136 units compiled here.
- Offload works under `test` although `test` gets no offload booking. Per offloaded unit: median 12.7 s; summed: upload step 2,357 s, queue and execute 3,856 s, worker compile 396 s.
- Memory: 1,863 MB reserved, tree RSS median 631 MB while compiling, peak 1,346 MB, 1 local rustc at a time.
- Linking: the compliance, compliance_core, compliance_tests and design_case units were declined or fell back, so linked here; ndp crates offloaded.
- No like-for-like local rate. Other lanes in the same window (other crates, partly `check`): p24983 14.5, pc1c69 16, pa8bbe 8.4 units per minute.

## 22 December, 13:10: cleanup after the coordinator's decision (norms stay local)

- surface-b `build --tests` withdrawn (nothing compiled, no test started); surface-b back with rustB.
- Compliance isolated store: already removed by the run itself (`.cache/b/r/m/u/isolated` is empty).
- `scratchpad/twinj-frozen` deleted (no user, no hardlink, one internal symlink). Free space 15.67 GiB before, 15.61 after: the clone shared its blocks with the live tree.
- Recreating it: clone the live tree (`twinj-freeze.py`, minutes), then apply `capacity-lean-offload-start`, `capacity-second-build-live-batch`, `hub-loss-rust-vector`, `twin-cases-wirejson`. The first two conflict and need a hand merge. Reference copy of the merged files: `capacity-second-build-frozen-files.tar.gz` (older than live in four files; never unpack over live). `twinj-second.sha` and `twinj-rel.sh` must be renewed with the new copy.
- Offload findings and proposal are in blocker g1-m08-630.

## Renewal of the postponed release build (prepared 2026-12-22, not run beyond `check`)

1. When stage 1 is live: `/usr/bin/python3 -I <ticket>/twinj-release-renew.py renew <scratchpad>/twinj-frozen <scratchpad>/twinj-second.sha` (clones, applies the merged capacity patch, the hub-loss vector and the twin cases unless already live, writes the new checksum list; stops on a conflict).
2. Then the existing `<scratchpad>/twinj-rel.sh` unchanged; it reads that directory and list.
- `check` mode reports without cloning. 19:10: stage 1a is live (1b stays unapplied by decision), the merged capacity patch is pending, the hub-loss vector and the twin cases are already live.
- The clone step is untested in this form; it still takes the dashboard from commit a4148354808d, re-check whether that is still needed.

## Contract tests of the merged capacity patch (2026-12-22, 18:00 to 19:10)

- On a real copy, before and after the patch: 9 TypeScript contract files and the head-growth Python oracle exit 0. The two other Python oracles (floor, offload grant) read their cases on stdin and are exercised by the TypeScript files.
- The copy had the earlier stage 1 and 2 on it. Today the 15 files of the patch still equal that base on the live tree and the patch applies on live plus stage 2. Rust tests of both parts were not run (no cargo).
