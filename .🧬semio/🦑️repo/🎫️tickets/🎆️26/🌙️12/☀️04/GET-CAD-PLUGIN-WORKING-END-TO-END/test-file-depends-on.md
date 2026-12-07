# `repo test-file` materializes the `dependsOn` of the owning test target

## Root cause
`repo test-file` resolved a runner (Vitest, Bun, Cargo) and ran it directly. It never ran the `dependsOn` of the `test` target of the project that owns the file. The CAD project (`@semio-tech/cad-js:test`) declares `dependsOn @semio-tech/s-spatial-kernel-semio-session-rs:wasm`, which produces `semio_session.js`; on a fresh checkout the layering test failed with `Cannot find module .../semio_session.js`.
An attempt to run the dependency from inside the Vitest runner (a nested `repo run` in the held snapshot lane) is the wrong place: the snapshot is already captured, so the produced bindings are not in it.

## Fix (before the snapshot)
- New module `🔬️test-file/🧱️prerequisites/🟦️.ts`:
  - `testFileOwningProjectV1`: owner = nearest project that declares Vitest configs reachable from the file (foreign projects excluded so unrelated files never inherit the CAD project), else the nearest ancestor with a project file.
  - `testFileDependenciesOfV1`: the full `project:target` entries of `targets.test.dependsOn`; a bare target belongs to the project; `^target`, non-string entries and other test targets are not prerequisites.
  - `ensureTestFilePrerequisitesV1`: runs `repo run <task>` one task at a time through the normal front door (task graph, cache, capacity gate; a cache hit when up to date), with one progress line per task in en and de, stops at the first failure with its exit code (a capacity refusal 3 is passed on), returns 130 when cancelled; the child gets SIGTERM on cancellation.
  - `ensureTestFileCommandPrerequisitesV1`: resolves the command line; nothing for `--dry-run`, `--affected`, `--remote-only`, or an unresolvable line (the command itself reports it); strips the verdict channel variables from the child environment; child output goes to stderr so `--json` stays clean.
- `📸️snapshot/🚪️door/🟦️.ts`: `snapshotDoorV1` calls it for `test-file` before admission and capture (not inside a snapshot, not in terminal-receipt mode). The snapshot is therefore captured after the dependency exists, and no nested `repo run` is needed in the lane.
- Policy (schema-first): `🔬️test-file/🧬️schema/🔣️.json` and `🔣️.json` gained `prerequisites.testTargetPattern` (`^test(-|$)`). Reason: the `repo` library project declares more than 300 `test-*` sibling targets as `dependsOn` of its `test` target; those are verdicts, not inputs, and running them for one file would be absurd. Only producers (`wasm`, `generate`, `build`, ...) are materialized.
- Texts (en, de): `prerequisite.start`, `prerequisite.met`, `prerequisite.failed`.

## Tests
`🧱️prerequisites/🧪️tests/`: `cases.json` + `cases.schema.json` (language-agnostic cases: owner, bare/full/`^`/object entries, siblings, shared deps, no project, no test target), `🟦️.test.ts`: Ajv validates the table, an independent Python reading (stdlib json/re) yields the same task lists, order and stop-at-failure with en+de lines, cancellation (130, nothing further run), command step (env stripping, dry run, unresolvable line).

## Nested lane "Invalid resource lease database ... (symbolic link ...)"
Genuine hazard of the lane layout: the lane (`~/.l/<id>/s/repo-N`) is a link farm; its `.cache/**` files and some store directories (`.cache/b/l/*`, `.cache/f/*`) are symbolic links to the live machine state. A nested `repo` that derives its lease store from the lane root (`SEMIO_WORKSPACE_ROOT` = lane) meets a lease database that is a link, and `databasePath` in `🔨️modules/🏃️process/🔒️leases/🟦️.ts` refuses a linked database by design (never follow a substituted store). Directory links are accepted only for the declared system links. Not changed here: the leases and lane layout are owned by the build-infra agents, and the refusal is the correct security stance. The door change removes the need for any nested `repo` in a lane for test-file. A follow-up for the lane owner: resolve the lease store from the machine-state directory (live) for nested invocations instead of the lane root.

## Verification
- `repo test-file -- 🧱️prerequisites/🧪️tests/🟦️.test.ts`: passed, 5 pass 0 fail (`🗑️generated/prereq-unit.log`).
- `repo test-file -- ✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔬️layering/🟦️.ts` (`🗑️generated/prereq-e2e.log`): the log shows `[test-file] Materializing prerequisite 1/1: @semio-tech/s-spatial-kernel-semio-session-rs:wasm (cache hit when up to date)`, then the graph plan for that one task (`tasks: 1 stale`, so a real wasm build is needed on this host) before any snapshot of the test run. At the time of writing the wasm task waited about 18 minutes for a capacity grant (host swap pressure, 8 running); the run was left in the background. Re-run the command later: once the wasm task is cached the prerequisite is a cache hit.
- Side effect to know: a prerequisite step runs a full `repo run`, so the first `repo test-file` on a fresh checkout is as slow as that build; later runs are cache hits.
