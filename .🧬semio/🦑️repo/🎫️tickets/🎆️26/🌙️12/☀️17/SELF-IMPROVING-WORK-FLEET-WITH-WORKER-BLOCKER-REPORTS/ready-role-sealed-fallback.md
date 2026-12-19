# Ready role sealed fallback (blocker g1-server-819)

## Problem

On a half-replicated live tree (m06 missing export `machineResolvedPathV1`, m21 missing `./🩹️torn/🟦️.ts`) the `build-agent` and its `ready` child die on import, so readiness and the auto blocker reports stop exactly then.

## Fix

Module `🛰️sidecar/🚦️ready/🪂️sealed-fallback` (schema `Fallback`, `FallbackPolicy` in the ready schema, en/de texts, Python oracle, vectors, tests):

- After 2 startup crashes (< 30 s run) in a row a fresh process imports the sidecar entry and the role module (`probeLiveImportV1`). Only a failing import sends the role to the newest intact local sealed code snapshot (`<root>/.cache/f/code/<digest>`, hashed against its seal, replica code loaded lazily); other crashes stay on the live tree.
- While sealed the live tree is probed every 30 s; the first clean import ends the child and the role returns to the live tree.
- Applied in two places: the agent supervisor for the `ready` child (`👷️agent/🟦️.ts`) and the launcher for the `agent` role itself (`🛰️sidecar/🟦️.ts`, decision right after the second crash, no ladder wait). A role of older snapshot code knows no `fallback` field, so the supervisor stamps it into `ready.json` (`stampReadyRecordV1`, atomic, `updatedMs` untouched) and removes it on return.
- `ready.json` carries `fallback` (digest, createdMs, crashes, exit, reason, en, de) and `generation`.
- Auto-report: `readyBlockerFallbackRequestV1` / `reportReadyFallbackV1` in `🚦️ready/📣️blocker-report` (degrading, fleet scope, same import fault on many workers is one blocker, bilingual suggestion, evidence `ready.json`), once per snapshot and reason.
- Not covered: "no intact snapshot" is logged and shown in the log only, not reported; store-held snapshots are not used (no `node_modules` beside them).

## Repo binary generation

The mesh `adopt` verb only adopts replica code snapshots. Now `ready.json` carries `generation` (installed `current.json` generation, `installedRepoGenerationV1`, moved into the light fallback module and re-exported as `readyInstalledGenerationV1`). `repo fleet why-not-ready` (TS and Rust twin, JSON schema, cases, Python oracle) compares it with the generation the group server reports in its own `ready.json`: row field `binary {state: current|behind|unreported|unknown, generation, expected}`; new kinds `sealed-fallback` and `binary-behind` (ready but on an older generation). Workers whose role predates the report show `unreported` without being blocked.

## test-file / bazel

Not reproduced: `repo test-file` on the why-not-ready test passed with the default backend nx (registry default). The text "is not provisioned on this host" belongs to the pinned test-tool door (`🧰️toolchain/📌️pinned`), reached when a suite binds a pinned tool (bazel) or `--tool=bazel` / `SEMIO_BUILD_TOOL=bazel` is chosen; `repo tools setup` provisions it. The real cost seen: 103 s capacity wait and 35 min wall time at load average 114. No code change made for this.

## Verification

bun 1.4.2: sealed-fallback 8/8 (vectors vs Python, controller, stamp, snapshot choice, probe, real supervisor round trip, real launcher round trip), why-not-ready 9/9 (also via `repo test-file`, 8/8 then), blocker-report 10/10. Existing timing tests `🔇️ready-silence-supervisor` and `💓️supervised` were flaky at load 114 (a direct supervisor run behaves). Rust twin edited but NOT compiled or run (repo test-rust stayed queued in the capacity ledger at load 114, and the installed repo mismatches the checkout contract); run `repo test-rust semio-framework-repo-cli::fleet_status::readiness` once capacity frees.
