ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H128/stage-H128
ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H128/stage-H128-tests

# Result H128 (11/28): true red baseline of the 537 files through the real runner, declared test preload, stale-test fixes

Nothing landed (only H120 lands). Stages: `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H128/stage-H128` (declared preload, task 3) and `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H128/stage-H128-tests` (stale tests, task 4). Raw data: `W/🗑️generated/H128/` (`true.jsonl`..`true4.jsonl` one row per attempt, `merged.jsonl`, `classes.json` per file class/area/worker/seconds). Scripts: `T/🧰️scripts/H128/` (`offload-census.ts`, `run-census.sh`, `classify2.py`, `story-identities.ts`, `broken-board-test-reds.md`).

## 1. True baseline (real runner on fleet workers, never locally)
`offload-census.ts` calls the production remote port of `repo test-file` (`createTestFileRemoteV1`, mode always) per file on idle Ready workers and records the structured result, worker and seconds; a file that no worker takes is recorded as `local` and is NOT run here (the coordinator is starved). Resumable, 4-8 files in flight; 5 passes, about 2.5 h wall. Workers used: m10 87 files, m12 84, m13 83, m01 80, m15 55, m02 47, m11 45, m06 21, m08 9, m14 9; median 9.3 s per file, max 345 s.

| of the 537 H119 reds | files |
|---|---|
| **green on the real runner** (raw `bun test` was wrong: missing managed tools/envelope, load timeouts) | **251** (47 %) |
| **red on the real runner** | **269** |
| no verdict (no worker took it) | 18 (14 return a non-JSON result from the worker every time, 2 no headroom, 2 store 507/deadline) |

H119's 28 "timeouts" produced 0 timeouts on the runner: they were host-load artifacts. The 31 "never ran a test" files: 2 still die before a test (`unclassified:died-before-test`), the rest ran.

## 2. Classification of the 269 true reds (rule-based on the runner tail; counts in `classes.json`)
| class | files | basis |
|---|---|---|
| stale test (code/fixture moved on) | 49 | Original custody required (23: product now demands an Original envelope/receiver the tests do not supply; reproduced locally with `repo test-file`, e.g. `⚡️caching/🧪️tests/🔗️import-edges/🔁️context` 11 of 13 fail), removed symbol `ReferenceError` (9), missing file (11), schema ref missing (5), cannot find module (1) |
| environment dependent | 34 | overlay/checkout/empty directory not replicated (17), workspace root or CLAUDE.md link (12), toolchain (4), concurrent edit/replica churn (1) |
| timeout | 0 | |
| product bug (confirmed) | 1 file / 3 sites | below |
| **stale-or-bug, needs a human** | **185** | assertion failures (96), tail cut or no error line (87), died before a test (2): not safely classifiable by rule; the tails are in `merged.jsonl` |

Top areas of the 269 reds: repo-lib/🧪️tests 69, repo-lib/🏗️build 65, repo-lib/⚡️caching 43, process/📦️artifacts 30, repo-lib/🏃️process 11, repo-lib/⚖️laws 8, repo-lib/🕸️dependencies 7, process/🧪️testing 6, 4 each: repo-lib/🗂️workspaces, repo-lib/🔍️discovery, process/🏗️build; 3 each: process/🔒️leases, repo-lib/🧪️testing; 2 each: process/🧭️routing, repo-lib/🧹️normalization; 1 each: process/🧹️scratch, process/🧪️tests, process/🔖️identity, repo-lib/🎛️commands, repo-lib/🏗️authoring, process/🧰️tools. Full per-file list: `classes.json`. Biggest single signatures: `toolchain-pins`/Go bootstrap (fixed in the stage), `framework-root-source-topology` (rust facade `📦️packages/🦀️rust/🦀️.rs` is classified `implementation`, expected `declaration`: the facade now has inline `pub mod` blocks; unfixed, needs a product decision), `package-discovery` toContain (7).

## Product bugs (left unfixed)
- Non-erasable TypeScript (TS1294, constructor parameter properties) in native entries, found by `🧪️tests/✂️node-native-typescript`: `⚡️caching/💾️storage/🔒️enforcement/📦️budget/🧩️images/🟦️.ts:34` (`RepositoryRelayoutSpaceErrorV1`), `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🎯️product/🟦️.ts:53` and `:59` (both under repo-lib; the test prints more offenders than its tail kept).
- `🧪️tests/🧭️fixture-placement` "all semantic-owner examples have true test ancestry": fixture payload files outside a tests folder, e.g. `✏️s/🧑‍💻dev/🏗️fem/📖️stories/🧭️coordination/🧫️fixtures/🕹️interaction.json`, `✏️s/🧑‍💻dev/🧩️puzzle/📖️stories/🎯️selection/🧫️fixtures/🔣️.json`, `🧰️framework/📦️packages/🟦️typescript/🌉️abi/🧪️testing/🧫️fixtures/🟦️.ts` (+ 3 more under `🌱️value`, `🎭️actor`; seen in the overlay).
- `🧪️tests/🤖️agent-client-configuration`: checked-in `.codex/config.toml` drifts from the declaration (generated asset, rewrite with the writer).
- Runner/offload: 14 files return "the result is not JSON" from a worker every time (list: `W/🗑️generated/H128/unrun.txt`); 100 attempts hit `fleet-store-full` on the coordinator store (96 % used), 159 `no-idle-machine` with 11 Ready workers (claim and headroom).
- Tooling trap: importing repo modules in a bun process after overlays existed fails with `Cannot find module … imported from …/scratchpad/H29/overlay/…` (stale transpiler cache, same content hash). `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0` avoids it (`run-census.sh` sets it).

## 3. Declared preload for offloaded runs (`stage-H128`, 13 files, schema-first, tested)
Usage: `SEMIO_TEST_PRELOAD=/abs/path/in/checkout/preload.ts[:other.ts] repo test-file <file>` (path list separated like `PATH`; `;` on Windows). No CLI flag: the runner needs no new surface.
- Protocol: the sandbox protocol names the variable (`environment.preload`, schema updated); `guardArgumentsV1` inserts the declared preloads (guard first, then declared in order) for the host runtime's test command, relative paths refused; new `declaredPreloadsV1`. The runtime contract `testPreload` is now "once per module" (bun and node adapters) instead of "never when anything preloads", so the guard and a declared preload compose.
- Offload: `Request.preloads[]` (`file`, `sha256`, at most 4) in the closed checkout-test schema; the requester reads the variable (`checkoutTestPreloadFilesV1`: inside the checkout or the file stays here as `unreadable-input`; the replica must know each digest); the worker waits until its replica holds each preload with the same digest, then runs `repo test-file --json -- <file>` with `SEMIO_TEST_PRELOAD` set to its own checkout paths and never inherits the variable. Same path, same bytes, same cut as the test file.
- Tests (all green in the overlay): sandbox (`guardArgumentsV1` vectors + a real `bun test` process that runs the declared preload), runtime adapters (`bun`/`node` once per module), checkout-test (schema under both validators with mutations, preload file vector, worker end-to-end via the real action executor: argv, env, digest/behind refusals, bad paths; requester ships preloads, refuses outside paths and unreadable digests, ships nothing), test-file remote (variable reaches the offload call).
- `repo land check stage-H128`: debug-lines, dangling-imports, **typecheck passed**; tests all green except `⚙️runtime/🧪️tests` 3 tests (TOML/YAML "every manifest of the repository" counts 0 files and the real-Node run), which read the repository manifests/git of the checkout; the overlay has neither. That file passed on the live tree in H119; not caused by this change (names and asserts unrelated) but **not re-proved live**. A landing gate waiver or a green re-run after landing is needed.
- Census use: `SEMIO_TEST_PRELOAD=$PWD/<ticket>/observed/📜️script.ts` with `offload-census.ts` (the preload must be replicated to the workers first; its tolerant variant of H119).

## 4. Stale-test fixes (`stage-H128-tests`, 3 files only: time went to the baseline)
- `🧪️tests/🧫️fixtures/🧫️storybook-discovery/🔣️.json`: three os stories moved to `✏️s/🧑‍💻dev/📖️stories/🎭️{plugins,shell,wgpu}` and 20 stories were added; fixture regenerated from the real parser (`story-identities.ts`, loadCsf). Overlay: the test file is green.
- `🧪️tests/🧭️fixture-placement`: scopes that do not exist as a directory (an empty `🧬️schema/` is never replicated) are skipped in the walk and the glob; the misplacement assertion is unchanged and now reports the real misplaced fixtures above (still red, honestly).
- `🧪️tests/🧰️toolchain-pins`: the bootstrap now provisions the pinned Go (`/semio/go/v…`, `-Tool "go"`); the test asserted the opposite. The first assertion is fixed; the rest of the body was checked by hand only (the overlay has no `.devcontainer`, so the file cannot run there).
Not done: the other 46 stale files (23 Original custody, 9 removed symbols …) need per-file product knowledge; 185 files await triage.

## 5. Test reds on the broken board
Proposal only, because the board (`💥️broken`, H114) is not landed: `T/🧰️scripts/H128/broken-board-test-reds.md` — row kind `test`; feeds: every `TestFileResultV1` appended to a per-origin ledger, dirty test files re-run by the shard owner, the census as weekly full sweep; a red baseline with NEW vs KNOWN so the 269 do not drown new reds, and `repo land check` refusing NEW reds in a changeset's own tests.

## Verdict
The raw census over-counted: 251 of 537 are green. True red 269 (+18 without a verdict), of which only 49 stale and 34 environment are classified; 185 need triage and 1 product bug cluster is confirmed. Land `stage-H128` after H116/H119 (needs the runtime gate waiver above) and `stage-H128-tests`; then census the preload on the fleet and keep the red baseline.
