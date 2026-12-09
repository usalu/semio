# Norm end-to-end state audit (2026-12-07, 14:07 CET)

Read-only audit. No source changed, no git write, no ticket operation. Sources: coordinator status 2026-12-06 (afternoon, night), reports dated 2026-12-06/07, `🗑️generated` logs and verdicts, `ps`, and `curl` against the preview ports. The `repo` MCP server failed to connect in this session, so nothing below was re-run through `repo`.

## 1 Verified green (with evidence)

- **Five browser components built.** `release-verdicts.txt`: `norm-eurocode-materials` exit 0 (20:35), `norm-eurocode-structural` exit 0 (21:14), `norm-eurocode` exit 0 (21:51), `norm-energy` exit 0 (22:08). Snapshot root `/Users/ueli/.l/3f08/c/cd62f739d3d4`. The 5th, `norm`, is not built (see 2.1).
- **15 app routes booted (chromium).** `🗑️generated/release-replay-010530-panes.log`: "15 passed (6.7m)" for `🧪️tests/🎭️acceptance` (boots all 15 standards). `release-replay-010530-routes.jsonl` holds 15 route records, ids din16798, din18599, din4108, en1990 to en1999, iso16757, vdi3805. Caveat: my grep found no en/de locale markers in these logs. The coordinator reports en and de as passing, but I could not confirm the locale split from the files.
- **EN 1992 joint Apply/Undo.** `release-replay-010530-joint-remedy.log` shows applied commits (`noteShellCommand`, `applied` outcomes) on `norm-en1992-outliner`.
- **Python oracle for `.feature` suite.** 3088 of 3099 scenarios in-process (coordinator night status). Rust subject side not run (about 1 day).
- **Dependency fix.** `pin-project-lite` 0.2.17 (yanked) moved to 0.2.19 in 185 non-ticket `Cargo.lock` files (`yanked-pin-project-lite-2026-12-07.md`). About 77 ticket probe locks still pin 0.2.17; they matter only if regenerated.
- **Host-capacity TS suite** 809/809 (afternoon status). Rust host-capacity suites green per night status (115 files, 765 tests).

## 2 Failing or blocked

### 2.1 Norm component build (5th component) and the release chain
- Cause: `release-live-build.log` ends with `error: unknown command "components"` (22:09). The root `components` verb moved to the native `repo` verb.
- Blocker: native `repo` install (`repo run repo-mcp:install`) fails every attempt with "Rust crate semio-framework-repo-schema-parsers exceeds its source boundary before the compiler: 14 of 32 files, 265149 of 262144 bytes" (last at 13:23; log `🗑️generated/native-install.log`). The file to fix is the schema-parsers crate size (over the 262144-byte cap by 2 KB), plus the 14 files of the boundary.
- `release-finish.sh` retries every 30 min. No retry verdict after 13:23 is visible, and no `release-finish.sh` process is in `ps`. Treat the retry loop as stopped.
- Last release verdict is the 4-of-5 state; no release-suite or profile-independence verdict exists.

### 2.2 Live preview on 6033 (and replay server on 6037)
- `curl http://127.0.0.1:6033/` (5 s): no answer (000). Port 6034 and 6030: no answer. The replay server on 6037 (`release-replay-010530-server.log`): no answer (000).
- Cause on record: `preview-6033-hang-2026-12-06.md`. The Bun runtime panicked (Bus error) and the esbuild child spun. Fixes in ticket root: `preview-liveness.ts` (watchdog), `serve-play-native.ts` (cleanup on exit), `restore-live-cohort-preview.py` (supervised restart). Whether the supervised restart is running: not visible (no `serve-play` process in `ps`). One `repo-watch serve` process (pid 75963, 16:46 elapsed, from `.cache/b/t/m/repo-watch/`) is not a preview.
- Smoke: `🗑️generated/smoke-6033.log` last attempts exited 130 (16:46, 16:46, 16:48, cancelled). The last exit 0 is 23:35 on Dec 5 (`release-verdicts.txt`). The night status's "smoke passed 7/0" predates these runs.

### 2.3 Editor workspace tests
| Workspace | State | Evidence |
|---|---|---|
| EN 1992 editor (`semio-s-artifact-norm-en1992-editor`, `--test integration`) | 53 of 54 and 54 of 55 passing; one failure: `tests_11::every_bundled_asset_evaluates_projects_and_obeys_the_projection_laws` | `en1992-full-53of54-b.log`, `en1992-direct-d5.log` (exit 101) |
| EN 1992 schema oracle | SIGKILL'd (memory warden) | `en1992-schema-oracle.status` = exit 137 |
| EN 1992 final verification | No `test result` line; last log at 09:18, "still running after 600 s" | `en1992-final-schema-1.log`, `run-en1992-final-verification.sh` |
| VDI 3805 editor | 29 of 35 at afternoon; 6 fixes live in source but not compiled; stored-index removal staged, NOT landed | `vdi3805-editor-failures-2026-12-06.md`, `🗑️generated/vdi3805-fix` |
| 14 other editors | In flight; no verdict files in `🗑️generated` | night status |

### 2.4 Handcrafted norm UIs
- Not met. `handcrafted-norm-uis-2026-12-07.md` finds that all 15 norm apps are thin wrappers over the generic `app-surface` shell (same single edit mode, same five roles, same 22/50/28 layout). This report is a target and plan; no implementation is visible.

### 2.5 Other blockers on the path
- **EN 1998 land.** Blocked by the stale-lock and offline-registry chain and by the import gate that exited 0 on refusal (`en1998-offline-registry-and-land-findings-2026-12-07.md`). `repo-sync-defects-2026-12-07.md` says the fix was made in source with tests; landing not verified.
- **Scheduler.** "Lost job runner" after sleep (`scheduler-lost-runner-2026-12-07.md`): wall-clock suspend treated as silence. Fix status not verified.
- **Window native suite.** 11 of 16 (afternoon and night). Long pole, depends on the `OriginalReceivingPrimary` refactor.
- **Rust `.feature` subject side (127 cases)** and scene cases (about 11 left): queued behind release build.

## 3 In flight (processes seen at 14:05)

- `cargo check ... -p semio-framework-pets-*` (14:06 elapsed): unrelated to norm.
- `native/bootstrap` bash and bun (04:19 elapsed): probably the native install retry; unconfirmed.
- Many `bun .../sealed/...` processes (up to 1:20 elapsed) and rustc units under `.cache/b/r/m/t/p/s/...` (scheduler). Owner not identified from the args; not confirmed as the norm chain.
- `repo-watch serve` (pid 75963). Not a preview.
- No `serve-play-native`, `preview-liveness`, `build-release-cohort-live`, `release-finish`, or `run-en1992-*` process is visible in `ps`.

## 4 Shortest ordered rerun for full end-to-end verification

Run from the repo root (`/Users/ueli/Documents/semio`), with `repo` (native) installed.

1. Make the native `repo` install pass: shrink `semio-framework-repo-schema-parsers` below 262144 bytes or split its files (the 14-of-32 boundary). Then `repo run repo-mcp:install`, and confirm `repo components --help` exits 0.
2. Build the 5th component and the release cohort: `sh "<ticket>/build-release-cohort-live.sh"` (snapshot, then `repo capacity run --memory=4608` build per component). Verify `release-verdicts.txt` shows 5/5 exit 0.
3. Release suite and profile independence: `sh "<ticket>/release-finish.sh"` runs `release-under-hold.sh`, which calls `run-release-suite.sh`. Or run `run-release-suite.sh` directly once 5/5 is built.
4. Live preview: `python3 "<ticket>/restore-live-cohort-preview.py" --supervise`, then `curl -m 5 http://127.0.0.1:6033/` must return 200. Then `sh "<ticket>/run-smoke-6033.sh"` must exit 0.
5. 15 routes × en/de: run the browser-route suite (`browser-route-locales-2026-12-05.md` for the command) against 6033, and check the locale split explicitly.
6. EN 1992 editor: fix `every_bundled_asset_evaluates_projects_and_obeys_the_projection_laws`, then `sh "<ticket>/run-en1992-final-verification.sh"`.
7. Other 14 editor workspaces, VDI 3805 land (`repo land check <stage>` then `repo land <stage>`), then `run-integration-suite.sh`.
8. Clean up the ticket `🗑️generated` folder only at ticket close, per CLAUDE.md.

## 5 Summary

- Built: 4 of 5 components. Blocked: `norm` by the native `repo` install (schema-parsers crate 2 KB over its cap).
- Routes: 15 of 15 booted in one chromium run; en/de split not confirmed in the logs.
- Preview on 6033 and replay on 6037: not answering. Smoke last failed (exit 130).
- EN 1992 editor at 54/55 (one projection-law test failing); VDI 3805 fixes staged, not landed; other 14 editors have no verdicts.
- Handcrafted norm UIs: not started (finding and plan only).
- No norm chain process is running now; the release-finish retry loop has produced no verdict since 13:23.
