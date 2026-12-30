# What leaves g1-m08 after rows 13, 15, 17, and what the older files break

Read-only, 22 December. Paths are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/`; `S/` is `📚️library/🏗️build/🏛️sealed/`, `R/` is `🤝️shared-worktree/🔁️replica/`.

## (a) The recapture

**The sealed implementation stays on this machine.**

- Written under `.🧬semio/🦑️repo/⚡️cache/implementation` (`S/🔣️.json:13`, git-ignored at `.gitignore:46`): loader `S/📤️promotion/🟦️.ts:640`, contents and snapshot `:642`, receipt and held list `:645`, pointer `current.json` `:649`, load verdicts `:237`, and `partition.sqlite` (`S/🔀️partition/📌️retention/🟦️.ts`).
- `S/` contains no network call, fleet store or publish call. `S/🔁️promoter` only captures and calls the promotion (`🟦️.ts:53-76`). `🛰️fleet-fetch` is not called by either.
- No other machine can take the promotion over from any path I found.
- It happens without an install: a command that finds drift promotes after 120 s of quiet (20 s for a readiness stage) (`S/🟦️.ts:176-183`, `S/🔣️.json` `promotion.settleMilliseconds`, `stage.settleMilliseconds`).

**What follows a new implementation and can leave the machine:**

| Path | Sends | Condition | Switch |
|---|---|---|---|
| Graph generation upload | graph fragments and input closures, noted with the implementation digest (`📚️library/🏗️build/🕸️graph/🕰️generations/🌐️remote-exchange/🟦️.ts:24`) | a remote cache endpoint and read-write access (`:611`, `📡️wave-upload/🟦️.ts:82-83`); this machine's `.cache/f/cache-facts.json` has access `read-write` | `SEMIO_REMOTE_CACHE_UPLOAD=false` (`🏗️build/🔣️policy.json:14`, `🌐️remote-cache/🟦️.ts:61`). Per process: it does not reach services already running or other agents' shells |
| Green generation | built CLI binaries | only after an install, and only on the server of the group (`💻️client/🔌️mcp/📜️script.ts:24-25`) | g1-m08 is not asked to |

Not traced: whether the fleet-status sidecar sends the sealed facts it reads (`🚢️fleet-status/📥️readers/🟦️.ts:126-156`), and what offloaded runs ship. Offloaded runs depend on the live tree, not on the recapture.

## (b) The replica

**Nothing leaves now. That is a state, not a guarantee.**

- The last event of g1-m08 in the store journal is of 20 December 09:32 (`/Volumes/semio-store/v1/origins/g1-m08/head.json`, segment 106). The marker `.cache/f/boot/rebaseline.json` is of 20 December 16:32. `.cache/f/unpublished-edits.jsonl` lists live edits as `held-back`, some under `🦑️repo`.
- The daemon publishes nothing while the marker exists and the replica is not caught up or the head comparison is not done (`R/🔄️engine-refresh/📮️publish/🦀️.rs:198-206`).
- When those gates pass it publishes and lifts the marker itself (`:209`). An edit made after the marker counts as local work and is kept and published, not restored (`:370`, `R/⚙️engine/🦀️.rs:449-457`).
- So edits of 1a are queued: they reach the fleet when the hold ends. This holds for every row, including 2, 3, 6 and 8.
- The daemon runs an installed binary; I read the live sources, not that binary.

## (c) Running builds at the switch

- A sealed command pins its snapshot group by process id (`S/🔀️partition/📌️retention/🟦️.ts:74-90`, `:121`); collection keeps live pins (`:149-150`), stage leases (`S/📤️promotion/🟦️.ts:389-403`) and two previous generations (`S/🔣️.json` `keepPrevious`). Its children inherit the digest (`S/📍️establish/🟦️.ts:24`, `:46`). So it keeps its old implementation until it ends.
- New commands take the new one.
- A process started from live source (warden 15030) keeps what it has loaded; a module it imports later is read from the edited file.

## Files older than their commit: what is broken

The 12 non-fixture files with the most missing lines (replica files left out). Nothing was fixed. No Rust was compiled.

| File | Missing from live | Caller or expectation | Effect |
|---|---|---|---|
| `⌨️cli/🧭️repo-cli/🦀️.rs` | `write_terminal_diagnostic_raw` | `⌨️cli/🧭️repo-cli/🏃️script-runtime/🦀️.rs:864`; defined nowhere in the tree | **The native repo CLI cannot compile** (read, not built) |
| `🛰️fleet-fetch/🧰️setup/🟦️.ts`, `🏗️built-artifacts/🟦️.ts` | `verifyStaged`: proof of a fetched output before it replaces the current one | `🧰️setup/🧪️tests/🟦️.ts:250`; `💻️client/🔌️mcp/🔨️build/📦️release/🔏️signed/🟦️.ts:48,55` pass `verifyArtifact` | A fetched release with a refused signature replaces the output before it is refused. 2 tests fail |
| `📦️dependencies/🪴️image-growth/🟦️.ts` | the call to `registerRepositoryCacheOverflowRemedyV1`, and growth without a reservation | `🏪️store/🟦️.ts:341` uses the registry; `📦️dependencies/💾️storage/🟦️.ts:119` imports the module for it; `🪴️image-growth/🧪️tests/wiring.test.ts:18` | A full dependency partition is grown only for commands that use the `🌿️storage` wrapper. 1 test fails |
| `🧹️cache-gc/⌨️command/🟦️.ts` | published-output retirement, tool baseline, directory readers | | Handled by row 17 |
| `🏡️resident/.../🗝️machine/🟨️.mjs` | size limit and link-race checks of the signing state | `stateMaximumBytes` is still declared in the identity schema and used by no code | Hardening lost; its tests still pass |
| `🛂️admission/🔁️reinstall/📜️diagnostics/🦀️.rs` | identity checks of the log files | `🔁️reinstall/🦀️.rs:368`, same signature | Compiles by reading; checks lost |
| `🛤️session/🔖️attempt/🧾️evidence.rs`, `🧭️runner/🗂️workspace/🦀️.rs` | renamed or widened items | callers use the live names | none found |
| `🕸️graph/📥️load/🔁️root-rebase/🟦️.ts` | older shape | live passes its test 4/4, HEAD 3/4; `contract.test.ts` fails on both | live is the newer one |
| `S/📤️promotion/🟦️.ts`, `🔁️reinstall/🦀️.rs` | changed lines only | live has more (`waitForLeader`, policy check) | live is the newer one |

The other 61 files of `silent-loss-candidates-2026-12-22.md` are unchecked.

## Merges prepared (nothing applied)

| Patch | Part | Content | Test that fails without it |
|---|---|---|---|
| `fleet-staged-proof.patch` | 1a | `verifyStaged` back in setup and built-artifacts; live's `publish` shape kept; one unreachable live line that called the old `finish(true)` dropped; live's signature check after placement kept | the 2 committed setup tests; new `🏗️built-artifacts` test with vector `🔣️signature.json` |
| `image-growth-remedy.patch` | 1a | the committed `d9a463a0f42c` file: remedy registration, growth under the exclusive image, margin, report import | `wiring.test`, `meter.test`, `🟦️.ts` (4 failures on live) |
| `cli-root-diagnostic.patch` | 2 | live `repo-cli/🦀️.rs` plus `write_terminal_diagnostic_raw`; `resident`, `fleet` crates and the library `run_record_command` stay | new `🧪️tests/🧭️root-names` (static, no native build) |
| `reinstall-log-identity.patch` | 2 | the committed identity-checked log owner, with live's `bounded-log` test mounted beside the committed tests | committed Rust tests `🔁️reinstall/📜️diagnostics/🧪️tests`; not compiled or run |

**Image growth: one test is changed, decide on it.** `removal-only.test.ts` (20 December) and `wiring.test.ts` (21 December) contradict each other. The live `🟦️.ts` follows the older one and is older than its committed siblings (`🌿️storage`, `📣️report`, tests). The patch takes the newer design and updates `removal-only.test.ts`: needed bytes include one growth step, and the line that expects a removal-only maintenance in the growth is removed. So the live behaviour is replaced, not kept.

**CLI:** of what the committed `repo-cli/🦀️.rs` has and the live one lacks, only `write_terminal_diagnostic_raw` is called (`🏃️script-runtime/🦀️.rs:864`); a scan of the other `super::` names there finds no further gap. `run_record_command` is declared and, as in the committed file, not called. No Rust was compiled or parsed (no toolchain selected in this shell).

**Stage 2 precondition:** without `cli-root-diagnostic.patch` neither stage 2 nor a release build of the CLI can compile.

Blockers reported (fleet): `g1-m08-687` (CLI), `g1-m08-688` (staged proof).
