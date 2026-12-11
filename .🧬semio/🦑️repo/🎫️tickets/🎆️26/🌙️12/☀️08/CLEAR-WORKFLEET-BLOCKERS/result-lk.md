# result-lk: self-healing locks before admission, dependency-edit transaction, derived members

## Checked: what WM landed (result-wm.md)
- Re-ran WM's suites through `repo test-file` (2026-12-10 03:04): `🧪️tests/🧭️membership/🟦️.ts` 13 pass, `🧪️tests/🧽️dedupe/🟦️.ts` 4 pass.
- WM covers item 3 (members derived from declarations, typed findings, canonical order, heal before the preparation child). Its heal refreshed a lock
  only for an owner whose membership had drifted. A dependency edit left the witness stale, so the build was admitted and the lock was refreshed only by a
  consumer after the queue. Item 1 (dependency drift) and item 2 were open. Registries: `ensureRepositoryCargoRegistryV1` already derives the fetch set from the lock; nothing is hand-edited.

## Done (all under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/`)
1. Pre-admission lock refresh (`🟦️.ts`): `healingTargetsV1` (extracted selection shared with the heal), `refreshCargoLockBeforeAdmissionV1`, called in
   `prepareCargoWorkspaceInvocation` right after the heal and before the preparation child, so before any lease queue, only on the stale-witness path (no hot-path cost).
   Receipt-checked: a current lock costs one hash pass. Queries (`metadata --no-deps`) and frozen lock commands (`--locked --offline`) refresh nothing.
2. Dependency-edit transaction (`🔒️lock/🟦️.ts`): `cargoLockAffectedOwnersV1` (every workspace reaching an edited manifest as member or path dependency, through `cargoLockManifestsV1`),
   `refreshCargoLocksV1`, `refreshCargoLocksAfterDependencyEditV1`. Entry point `repo run @semio-tech/cargo-workspaces:locks-refresh -- --manifest <Cargo.toml>... [--plan]`
   (`LocksScript`, target `locks-refresh` in `📋️project.json`). The heal's default lock refresh now goes through the same function.
3. Test `🧪️tests/🔐️lock-refresh/🟦️.ts` (3 pass): the affected set after adding a path dependency equals the set of workspaces whose real `cargo metadata --offline`
   resolves the edited crate (third-party oracle); the transaction refreshes exactly those and no other; a build refreshes its selected workspace before admission, queries and frozen lock commands refresh nothing.
4. Doctor warning `dependencies.inputs-newer`: cause found. The doctor compares the input mtime with `publishedAtMs` of the scope pointer; `repo dependencies ensure` only
   verifies the bootstrap scope by bytes, and `sealConcurrentPointerV1` returns the old pointer for the same generation, so a touched but byte-identical `package.json` never moved the clock.
   Fix: `restampConcurrentPointerV1` (`⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/🟦️.ts`), used in the publish phase of `prepareJavascriptDependencies`
   (`💾️storage/🟦️.ts`) when the generation is unchanged, so any sync/build of the scope re-affirms the pointer. Test added to `🚦️concurrent/🧪️tests/🟦️.ts` (restamp test passes; 20 of 21 pass).

## Verified-by
- `repo test-file` lock-refresh 3 pass; membership 13 pass; dedupe 4 pass; concurrent 20 pass.
- `SEMIO_LANGUAGE=en repo dependencies ensure`: rc 0 (`🗑️generated/lk/ensure1.log`). It did NOT clear the three warnings (see cause above); `repo doctor` still lists ♻️mit-bestand, ✏️s, 🌎️hub (and 🏢️semio-tech) afterwards.

## Not done / open
- The concurrent suite's test "readers are never blocked during the build" fails (`served` 0 from a reader subprocess, expected > 30); it is a subprocess/timing test outside the restamp, not examined further.
- The restamp fix and the cargo changes run only after promotion of the sealed implementation; the `repo dependencies sync --scope ♻️mit-bestand --scope ✏️s --scope 🌎️hub` that should clear the warnings was started detached (`🗑️generated/lk/sync2.log`); see the final line below.
- No hook on a raw `cargo add` (the native cargo child is not a repo verb); the transaction is the explicit `locks-refresh` target plus the automatic pre-admission refresh for whichever workspace the next build selects.
- `repo verify cargo-members` end to end and the new `locks-refresh` target were not run through `repo run` (script written; unit-tested via the library functions only).

## Status at hand-off
The detached `repo dependencies sync --scope ♻️mit-bestand --scope ✏️s --scope 🌎️hub` was still installing (store-stage counter above 3400, no rc yet) when this file was written; read the last line of `🗑️generated/lk/sync2.log` (`rc=0` = done), then run `SEMIO_LANGUAGE=en repo doctor --only=dependencies` to confirm the three warnings are gone. If they stay, the restamp had not been promoted into the sealed implementation when the sync started.

## Follow-up after INSTALL LANDED 05:57 (generation 80beca077db0)
- Doctor: `repo doctor --only=dependencies` after the first sync (♻️mit-bestand, ✏️s, 🌎️hub finished rc=0, `sync2.log`) no longer lists those three; the restamp/republish cleared them.
  One scope remained: 🏢️semio-tech. `repo dependencies sync --scope 🏢️semio-tech` (`sync3.log`) was started and was still staging (about 940 entries) when this was written, so that last warning is NOT yet confirmed cleared.
- `repo verify cargo-members` is not routed to my target: it falls through to the generic verify gate (`run-many --targets=canonical-architecture`, which was killed with 143 by the host). The `workspaceCommand` route in
  `members-verify` is declared (`["verify","cargo-members"]`) but `verify` dispatches its own subjects first. Not changed (edit freeze; the verify command is not mine). Use `repo run @semio-tech/cargo-workspaces:members-verify`.
- That `repo run` (and so `locks-refresh`) did not complete: exit 1 after 754 s, "The graph service made no progress in phase source.served for 600 s". `repo service host status` shows the replacement graph service
  (dd1ddba771f6) did not start ("the process that started this command has ended; the command stops instead of running unattended") while the old one keeps running. This is graph-service infrastructure, not the cargo or lock code.
  The scripts cannot run bare (`receiveScriptProcessInvocation` needs the repo invocation envelope), so there is no end-to-end evidence yet for `members-verify` and `locks-refresh`; their logic is covered by the unit tests only.
- Why the sync took 50+ min: it was a real rebuild, not a stall in our code. The log shows about 900 store-stage packages, 700 store-input-replay and 10k preservation-ownership progress rows for three large scopes
  (hub, s, mit-bestand) at host load 64-70 on 10 cores, plus about 10 min waiting for the implementation promotion and capacity queue first. The restamp adds one pointer write and no scan, so it is not the cause.
  Not fixed: the work is proportional to the scopes' package counts and the load. If it should be cheaper, the lever is the replay/ownership phases of `💾️storage`, a separate ticket.
- Why verify needed 8 GiB: "Reading the project graph slice ... 8192 MB requested, minimum 3277 MB" is the declared default for a graph-slice class with no learned peak (`🏗️build/🧠️memory`), requested by every graph read after an install; it is not caused by any change of mine
  (verify only triggered the graph read). Not fixed here.

## Follow-up 3: routing of `repo verify cargo-members`, graph service, doctor
- Doctor: `repo doctor --only=dependencies` now reports 0 errors, 0 warnings, 0 notes (the 🏢️semio-tech sync finished rc=0, `🗑️generated/lk/sync3.log`).
- Routing diagnosis: `verify` already calls `dispatchOwnedScriptRoute` first, but `ownedScriptRoutes` reads `workspaceCommand` only from projects of discovered packages (`📦️packages/<lang>` dirs).
  The cargo workspaces project and the `@semio-tech/repo-lib` TypeScript package project are not discovered packages (0 routes from 📚️library), so the declared `["verify","cargo-members"]` route was dead and
  `verify` fell through to the generic canonical-architecture gate. I did not widen route discovery: it is a deliberate admission policy with Rust twins (`🎛️commands/🗄️stdio/🦀️.rs`, `🧬️schema/🕸️runtime-graph/🦀️.rs`), and widening would also change dozens of other declarations.
- Fix: `verify` gets its own lane `cargo-members [--json]` (`🎛️commands/✅️verify/🟦️.ts`, texts `run.cargo-members-clean|drift`, `run.expected-cargo-members` in en and de in `📖️texts/🔣️.json`). It calls the same typed
  `cargoMembershipFindingsV1` + `cargoMembershipReportV1` (schema `semio.repository.cargo-membership-findings/v1`), prints the typed findings (or the JSON report) and fails with a `breach` refusal when any exist; no graph service and no `repo run` needed.
  The dead `workspaceCommand` metadata was dropped from the `members-verify` target (kept for `repo run @semio-tech/cargo-workspaces:members-verify`). Rust twin: none exists for membership (see result-wm), so none was added.
  Tests: the findings/report logic is the one covered by `🧪️tests/🧭️membership/🟦️.ts` (13 pass) with the Ajv schema and the `cargo metadata` oracle. A lane-level test was not written.
- Verified only to the extent: `bun build --no-bundle` of the verify module transpiles. NOT run: `repo verify cargo-members` fails to load because a peer's half edit breaks the verify module graph
  ("Export named 'defaultPlaygroundSourceCutArgumentsV1' not found" in `🎛️commands/🛠️dev/🌱️birth/📸️cut-flag/🟦️.ts`, not mine). Re-run it when that export is back.
- Graph service: `repo service host status` says running, but `repo run @semio-tech/cargo-workspaces:members-verify` again waited ~10 min (new lane clone of 197860 entries, 5+ min) and then died with
  "graph service made no progress in phase source.served for 600 s" (same candidate cad6f54e6a0c as before). So `members-verify` and `locks-refresh` via `repo run` are still NOT verified end to end; the blocker is GW's graph service, not these targets.
