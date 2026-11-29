# Frozen-Source Routes for the Draw Dev Component (read-only audit, 2026-11-29)

Scope: read-only. No build, no process started, no repo-modifying git command. `repo --help` was not run; help text was read from the operations help fixture and the source. Paths are relative to `/Users/ueli/Documents/semio`. Labels: VERIFIED = read in source or ticket; INFERRED = my reading, not run.

## The stale verdict (what refuses)

- Refusal text is built at `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts:197`: `Host component ${hostPluginId} is ${host.kind} — ${detail}`. Rule at lines 160-180 (`preparedComponentVerdict`): `stale` when the component source verdict is not `current`.
- The verdict is `readComponentSourceVerdictV1(directory, repoRoot)` (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts`, lines 105-118). It re-hashes each row of the module's `🧾️sources.json` against `liveSourceSha256V1(repoRoot, path)` (lines 85-92). So it compares the built module with the live tree under `repoRoot`.
- `repoRoot = findWorkspaceRoot()` (`🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔍️freshness/🟦️.ts:22`). `findWorkspaceRoot` (`🧰️framework/🔨️modules/🏃️process/🧭️routing/🟦️.ts:115`) starts from `SEMIO_WORKSPACE_ROOT`, then `REPO_ROOT`, then cwd. VERIFIED.
- No env var, flag or code path that skips or relaxes the verdict was found (grep of `🧰️framework` for skip/freshness/stale flags: none). VERIFIED by grep, not exhaustive.
- The stale test is `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🔌️staging-root/🟦️.ts:145`.

## Snapshot mechanisms that exist

Two different things share the word "snapshot". Do not conflate them.

1. Source snapshot front door (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/`). Policy `🔣️.json`: `cargo`, `test-file`, `typecheck`, `test` run in `root` mode; `run`, `run-many` run in `digest` mode. Env: `SEMIO_SOURCE_SNAPSHOT_MODE` (`off` | `digest` default | `on`), `SEMIO_SOURCE_SNAPSHOT_DIGEST`, `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`, `SEMIO_SOURCE_SNAPSHOT_RECEIPT` (`🟦️.ts` `snapshotDueV1`, `snapshotRunV1`). Texts in `📖️texts/🔣️.json` say "build it once with SEMIO_SOURCE_SNAPSHOT_MODE=on". VERIFIED. `dev`, `prepare`, `activate`, `serve`, `component` are NOT in the policy, so the Draw staging pipeline does not run on a snapshot. VERIFIED.
2. Checkout snapshot member (`🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/`, script `📜️script.ts`): `capture [--workspace=DIR] [--entries=a,b]`, `verify ROOT`, `prune`, `forget --step=NAME`. Creates an immutable copy named `s/<12 hex digest>` (COW clone, read-only, `node_modules` as links) and prints `root` and an environment. Env names: `SEMIO_WORKSPACE_ROOT`, `SEMIO_MACHINE_STATE_DIRECTORY`, `SEMIO_SOURCE_SNAPSHOT_DIGEST`, `SEMIO_SOURCE_SNAPSHOT_ORIGIN` (+ a root name in `protocol.environment`). Its tests live in `🧪️tests/🟦️.ts` (capture consistency, cancel, root refusal). Used by native-build (`…/⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts:14` imports `requireCheckoutSnapshotRootV1`) and by the unit cache. The MIT-BESTAND note `…/🎫️tickets/🎆️26/🌙️11/☀️17/MIT-BESTAND-DEMONSTRATOR-CDN-REDEPLOY-READINESS/🔬️snapshot-release-builds-1126.md` calls it new and tested. VERIFIED in source. Whether Draw's build/serve uses it end to end: NOT verified.

## Options, best first

### 1. Checkout snapshot as the workspace root for the whole component chain
- Command (INFERRED chain, not run): `repo ./🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/📜️script.ts capture` then `SEMIO_WORKSPACE_ROOT=<snapshot root>` for `prepare draw react prototype`, `activate draw react prototype` and `serve draw react prototype` via `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts`.
- Why it could work (INFERRED from VERIFIED code): `findWorkspaceRoot` honours `SEMIO_WORKSPACE_ROOT`, so the verdict and `builtPluginModulesRootIn(repoRoot)` both move to the snapshot. Sources and module then agree, and the verdict is `current` by construction.
- Documented/supported: the checkout-snapshot member is in code with tests, but no ticket documents this chain. Not documented as a dev route.
- Does NOT prove: that the 85-minute Draw wasm build runs inside the snapshot without rebuild churn; that `serve` honours the snapshot root for its vite and module roots; that the browser probe on port 6064 then sees the frozen component. Not run.
- Weakens a check: NO if the whole chain uses one root. NOT ALLOWED if the live `activate` or `serve` is pointed at a module built from a snapshot (or a receipt or `sources.json` is copied across roots). That would make the verdict compare the wrong tree.

### 2. Source snapshot mode `on` for test-type commands (documented)
- `SEMIO_SOURCE_SNAPSHOT_MODE=on repo cargo …` (or `test-file`, `typecheck`, `test`). VERIFIED in `snapshotDueV1`.
- Use: frozen Cargo/test checks for the Draw crates (e.g. the native law files in option 4).
- Does NOT prove: anything about the staged component or the served browser build. `run` stays `digest` and only reports the digest.
- Weakens a check: no. It runs the command in a child whose checkout is the snapshot (`root` mode).

### 3. Private serve instance per agent (documented in ticket, not in code docs)
- Ticket `…/☀️28/PRIVATE-DEV-SERVERS-AND-STURDY-JOURNEYS-PER-AGENT/report.md`. `serve` now leases a private instance under `browser/<mode>/instances/<ownerKey>/<variant>/` with an OS-chosen port (`S_OS_PORT` overrides). Follow-up lease holder/port-claim/served-build record is in the same report. Code: `…/♻️activation/🪪️instance/` and `…/♻️activation/🌐️serve/🟦️.ts:68`.
- Documented: ticket only (VERIFIED). The live two-agent law ran on a Mac (report). The end-to-end `journeys-generation3d` run was NOT verified there.
- Does NOT prove: source freshness. Staging into an instance still runs the same verdict against the live tree, so an edit during the 85 minutes still refuses. It isolates port, receipt and module root only.
- Weakens a check: no.

### 4. Native reproduction (law tests, not the browser journey)
- Native Rust laws for the four Draw scenarios (VERIFIED they exist; NOT run here):
  - `demo_then_blank_example_load_settles_two_consecutive_replacements`: `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️archive-load/🦀️.rs`
  - `eight_concurrently_admitted_nudges_all_settle_and_move_eight_steps`: same root `…/🔬️unit/🪟️window-laws/🦀️.rs`
  - `export_document_downloads_png_dxf_and_dwg_with_their_own_media_types`: same root `…/🔬️unit/🖼️canvas-laws/🦀️.rs`
  - `png_export_command_publishes_one_real_download_from_the_registered_factory`: same root `…/🔬️unit-2/🔷️node-laws/🦀️.rs`
- Run command (from the Draw ticket, not run): `repo tools exec …` via `native-driver-2026-11-28.py` (serial, one capacity request). Last recorded state in `draw-native-tests-2026-11-28.md`: editor-tests compile errors (E0283, E0433) and a check round with errors.
- Native trace replay (the "REPRODUCE-PLUGIN-RUNTIME-FAULTS" route) is only a design plus partial status (`…/☀️28/REPRODUCE-PLUGIN-RUNTIME-FAULTS-NATIVELY-IN-SECONDS/design.md`, `📓️status.md`). Landed: guest-fault typed record and stale verdict. Not landed: native guest table, trace recording and replay of a browser probe (next steps 3-4). So a Demo-to-Blank browser session cannot yet be replayed natively. VERIFIED from status.
- Does NOT prove: the browser stall. `…/☀️26/…/blank-switch-stall-2026-11-26.md` places the stall in the browser harness (ReturnedReads, boot and blank switch). A passing native law does not reproduce that stall; it only shows the law. Also, the native binary route (`guest-native-current.ts`) runs an existing native lifecycle binary against one publication; it does not record or replay browser calls.
- Weakens a check: no.

### 5. Fleet broken sweep snapshot (check only, not a build)
- `repo fleet broken sweep` runs `cargo check` and `repo typecheck` on a consistent source snapshot (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/💥️broken/`). Help text in `⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json`.
- Use: confirms Rust and TypeScript compile on a frozen tree. Not a dev server, no staging.
- Weakens a check: no.

### 6. NOT ALLOWED
- Bypassing `activation/🟦️.ts:197` or `readComponentSourceVerdictV1`: editing `sources.json`, the receipt or `sourceTreeDigest` to match, or passing a root other than the one the module was built from.
- Pointing `SEMIO_WORKSPACE_ROOT` at a snapshot only for the verdict while staging the live module.
- Hand-copying a staged module directory from a snapshot into the live `modules/`.
- Note for completeness: `repo run`, `run-many` in `digest` mode never freezes; treating its digest as proof the staged module is current would be wrong.

## Bottom line

- Best candidate: option 1. Frozen-root chain through `checkout-snapshot` plus `SEMIO_WORKSPACE_ROOT`. Code-supported but undocumented and unrun. Needs one verified run before a dev relies on it.
- Documented and supported today: option 2 (cargo/test checks on a snapshot) and option 3 (private serve, same freshness rule, fixes contention not staleness).
- Not available: a native Demo-to-Blank replay with nudges and PNG export that reproduces the browser behaviour. Only law-level tests exist.
- Not verified: anything about the Draw build duration or outcome. I did not run any build.
