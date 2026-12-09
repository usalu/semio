# Draw End-to-End Status (2026-12-07)

## Blockers found and fixed

| # | Blocker | Fix |
| --- | --- | --- |
| 1 | Every `repo` command failed with `exact managed workspace Source binding required`, because `~/.local/bin/repo` is the stale launcher 1.0.0. | Started a bootstrap setup. It produced a verified seed launcher 1.1.0. For the Draw runs, `📜️activate-draw-react.sh` and `📜️serve-draw-react.sh` honour `REPO_PATH_PREFIX`, which puts that seed first on PATH so that nx child tasks spawning `repo` use it. The installed launcher is unchanged until bootstrap completes. |
| 2 | Bootstrap `cargo fetch` failed: `semio-framework-repo-schema-json-text` pointed one level too high for `semio-framework-repo-discovery`. | The path in `📚️library/🎛️commands/🧬️schema/🪞️parser-projection/🔡️json-text/📦️packages/🦀️rust/Cargo.toml` is now `../../../../../../🔍️discovery/📦️packages/🦀️rust`. |
| 3 | Bootstrap failed because `semio-framework-repo-graph-producer` declares `pub mod targets;` but `targets.rs` was never written. | Delegated to a separate Sonnet agent. Its report goes to [native-producer-targets-module.md](native-producer-targets-module.md). |
| 4 | The graph admission budget had no rows for the Draw react activate and dev targets. | Added 1450-owner rows for `activate-draw-react-prototype` and `dev-draw-react-prototype`, the same as CAD. |

| 5 | Snapshot-mode execution failed with `Original build bootstrap repository required (b7fa2409)`. | Already fixed in live source at 14:22 by a peer; see [snapshot-bootstrap-root-fix.md](snapshot-bootstrap-root-fix.md). The run had pinned older tool code, so Draw runs now use `--source=live`. |
| 6 | Nested `repo cargo` in `framework-actor-rs:typegen` was refused with `Original Repo build caller required (849c4019)`. | The seed launcher is not the native CLI and does not set `SEMIO_REPO_BINARY`, so nested calls reached the TypeScript kernel, which refuses an Nx caller by design. The native CLI 1.1.0 is now installed in `~/.local/bin`, and the runs use it with `SEMIO_REPO_BINARY` set. See [nested-cargo-caller-refusal.md](nested-cargo-caller-refusal.md). |

| 7 | With the native CLI, nested `repo cargo` failed with `Repository Cargo ingress unavailable` (exit 2). `runNativeCargoWordsV1` passed the private caller variables `SEMIO_SCRIPT_PROCESS_INVOCATION` and `SEMIO_SOURCE_SNAPSHOT*` to the public native ingress, and `build_request::read` refuses them. Every Cargo call from an nx task was affected. | `🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🛤️native/🟦️.ts` now builds the child environment with `nativeCargoEnvironmentV1`, which drops exactly `NATIVE_CARGO_PRIVATE_CALLER_VARIABLES_V1`. Fixture cases in `🧪️tests/🔣️.json` and a cross-check that parses the refused list out of the Rust `🛂️admission/🦀️.rs`: 5 tests pass. The public ingress from a clean environment returned rc=0. |

## Route

See [draw-dev-serve-route-dec07.md](draw-dev-serve-route-dec07.md):
1. `📜️activate-draw-react.sh` runs `repo run --source=snapshot @semio-tech/framework-os-dev:activate-draw-react-prototype`.
2. `📜️serve-draw-react.sh` runs `bun ./📜️script.ts serve draw react prototype` on port 6064.
3. Browser journeys: draw a rectangle, change its colour, undo and redo, in English and in German.

## Runs

- `repo run @semio-tech/draw-js:test`, first attempt: every prerequisite generator failed on the stale launcher in child tasks. A rerun with the seed on PATH is in progress; its log is `🗑️generated/draw-js-test-dec07b.log`.
- Activation, first attempt: stopped while it was still in graph planning, because it would have hit the same child-launcher failure. A rerun is in progress; its log is `🗑️generated/activate-draw-react.txt`.

## Activation run at 20:10

The graph plan finished after about 95 minutes. Of the 30 tasks, 8 succeeded, 4 failed, and 18 did not run because a dependency failed.

| Task | Cause | State |
| --- | --- | --- |
| `framework-actor-rs:typegen` | The nested native `repo cargo test` refused with `Prepared pinned Cargo test runner required`: `cargo-nextest` is not on the child's PATH. | Under investigation; see [nested-native-cargo-admission.md](nested-native-cargo-admission.md). |
| `ui-contract-rs:generate` and `framework-os-shell-rs:typegen` | The nested native `repo cargo -- <cmd>` refused with `no machine capacity grant or registered Cargo tool`, because `try_light_exec` returned `None`. | Same investigation. |
| `os-plugin-native-transpile-rs:build` | `Unowned artifact directory .cache/b/p/m/browser/prototype/tools/native-transpile/darwin`: a stale binary from Nov 21 with no `.semio-artifact.json` marker. | Removed. It is regenerable machine cache. |

## Serve

- Serving directly with `bun ./📜️script.ts serve draw react prototype` is refused with `Original native caller capabilities required`, which is by design: native caller grants exist only under `repo run`.
- The serve route is therefore `📜️dev-draw-react.sh`, which runs `repo run --source=live @semio-tech/framework-os-dev:dev-draw-react-prototype`. Set `DEV_EXCLUDE=1` after a completed activation.
- The catalog `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🚀️playgrounds.json` exists and includes `draw`.

## Nested native Cargo admission (fixed at 20:55)

See [nested-native-cargo-admission.md](nested-native-cargo-admission.md).

- **`cargo-nextest` missing from PATH (TypeScript):** `nativeCargoEnvironmentV1` now puts the pinned Cargo tool directories that are already provisioned (`cargo-nextest`, `cargo-llvm-cov`) first on PATH. 7 tests pass.
- **Capacity grant refused (native):** the inherited grant rows have no `revision` field, so the native child refused them. A peer fixed this in `🌡️host-capacity/⌨️command/🏃️run/🦀️.rs`. Bootstrap setup rebuilt the native runtime, now generation `5970623…`. The repro `nested-native-cargo-admission-repro.sh grant` now returns the project root.
- Killed stale `repo run` processes left from the failed runs, and stale bootstrap watcher shells.
- Started new runs: the activation (log `activate-draw-react.txt`, previous log `activate-draw-react-prev.txt`) and the draw-js test (log `draw-js-test-dec07f.log`).

## Runs from 21:55 to 22:45

- **Fixed in the activation:** `ui-contract-rs:generate` and `framework-os-shell-rs:typegen` now pass. The native capacity-grant fix works.
- **`framework-actor-rs:typegen`:** an offline `cargo metadata` could not find `ahash 0.8.12`, because the native test verb ran with the default `~/.cargo`. A peer added `bind_cargo_home` to `🎚️test/🦀️.rs` at 21:17, and bootstrap `dec07g` rebuilt the native CLI to include it.
- **`🔒️enforcement/🏗️compiler/🟦️.ts`:** a peer edit at 21:58 used `readNativeCallerAuthorityV1` without importing it, so `native-transpile` and `canvas-font-assets` failed. I added the import, and the module loads.
- **Graph slice worker:** failed deterministically on `schema.$defs.Retention.const`, because a peer edited `💾️owner-checkpoint` before its schema. The peer added the schema at 22:40.
- **Reruns:** the activation (log `activate-draw-react.txt`) and the draw-js test (log `draw-js-test-dec07h.log`). Logs of earlier attempts are kept as `-prev*`.

## Dec 8, 01:00 to 02:50

- **Live mode:** repeated restarts because sources were stale (peer churn), so both runs switched to `--source=snapshot`.
- **Snapshot b:** captured peer half-edits: `/gates is required`, duplicate key `alone`, and the missing `sizeHostNeedV1`. The draw-js test was rerun after the peer completed the change (01:40).
- **Graph service host:** had run for 7.5 hours (pid 6691) on implementation older than `📚️library/🟨️.mjs` (19:33), so every run restarted on stale implementation. Killed it.
- **Snapshot c (draw-js test):** failed with `Original derivative source changed` from `🔗️derivative/🟦️.ts`, an Nx SDK base recheck. The likely cause is the concurrent activation using the same shared SDK cache. The draw-js test is deferred until the activation finishes.
- **Report:** [progress-and-speed-dec08.md](progress-and-speed-dec08.md).

## Dec 8 05:30 — Root cause of "Original derivative source changed"

- **Symptom:** the custody stamps of the pristine Nx SDK base (`.cache/b/t/m/sdk/<hash>`) changed every 3–7 minutes. In `core/graph`, `main.js` got a new inode and ctime with its mtime preserved, and the directory mtime changed while its entries stayed the same.
- **Writer:** the CAS adopter `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧲️adopt/🟦️.ts`. The `tool-installs` place (`.cache/b/t/m`, reflink mode) swaps every large quiet file for a clone of its stored object: clone, `utimes`, then rename.
  - A clone keeps `nlink=1`, so nothing marked the file as already adopted. **Every run re-cloned every file** (all 19 Nx projections plus the SDK base, the Rust toolchain dylibs and the downloads, all at 05:11:22). That churned inodes and ctimes and broke every custody check that reads them.
- **Fix (test-driven):**
  - Places now carry a schema-declared `exclude` list. `tool-installs` excludes `sdk` and `nx`, whose owners authenticate exact inodes and ctimes.
  - Reflink places keep a clone ledger (`<cas root>/v1/r/<sha256(place)[:32]>.json`, keyed by `dev:ino:mtimeMs:size`), so a clone is made once and later runs skip it.
  - Test: `🧲️adopt/🧪️tests/🟦️.ts` with the language-agnostic fixture `🧫️clones.json`. The adopt tests (3) and the cas-suite adoption tests (5) pass.

## Dec 8 07:45 — Activation 05:17 died after 2 h 25 min of graph planning
- **Cause:** a peer's temporary trace instrumentation (`__tr` = `appendFileSync`, in 6 files under `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening`, `🛠️tools`, `⌨️command/🌐️host`, `⌨️command/🧰️utility`) writes to `.../🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END/🗑️generated/trace.log`. That folder was missing here, so `openRepositoryCachePartitionV1` threw ENOENT in the resident graph service (reference 121e156a).
- **Action:** created the peer's `🗑️generated` folder (non-invasive; the peer's tracing stays in place) and restarted the snapshot activation at 07:45.
