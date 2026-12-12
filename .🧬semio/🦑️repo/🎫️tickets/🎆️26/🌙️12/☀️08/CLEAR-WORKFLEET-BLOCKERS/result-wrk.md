# Lane WRK (12/11 Midday): worker readiness faults

## Done
1. g1-m10 EACCES lstat `◻️2d/.../Cargo.toml` (repo-mcp, snapshot walk). Not reproducible from here: the dir is 0755 on the server, no replica code chmods directories (only materialise toggles u+w on files), and the race table only treats EACCES as a race on win32. Cause on the worker is unknown (a parent dir without search permission or macOS consent) and cannot be read from the logs. Readiness fix: `EACCES: permission denied, <syscall> '{root}...'` is now a `sourceTransientPatterns` entry, so such a fault retries when the replicated tree changes (or after the back-off) instead of staying a plain `stage-failed`; the test cases are added in `🧱️source-transient/🟦️.ts`.
2. g1-m14 "registry handoff refused" (native). Real bug. The bootstrap (`🐚️.sh` and `🔵️.ps1`) reuses an installed command after `--help` plus the digest receipt, but the launcher refuses every bound verb when its baked registry authority differs from the checkout's. The reused command therefore failed `dependencies ensure` forever (44 attempts). The verifier (`verification/🟨️.mjs`) now exports `registryHandoffRefusedV1`: it sends the same `--semio-repo-registry-handoff={root,sha256}` the frontend sends and checks the refusal text. Its CLI prints an empty path (cold setup, so the seed is rebuilt from the checkout) when refused. Both shells use that CLI, so no shell edit was needed. Run against this host's command: not refused, and it prints the path.
3. g1-m03 "Repository tool dispatch exited with 1". The probe `repo tools exec --light bun -- -e ...` works on this host (printed the challenge, exit 0). On m03 the frontend printed its usage text, so the installed frontend rejected an argument. This is consistent with a stale frontend or a lagging checkout, as the replica-catching-up refusal says. The error hid the cause (stderr was dropped). `probeNativeRepoToolDispatchV1` now appends the first stderr line to the error message, so the next failure names it.
4. g1-m06/m17 `launcher/🚪️shims/🟨️.mjs`. The file exists here (2739 B, Dec 10). It is replica lag: m17's attestation shows backlog and `replica-catching-up` already waits; m06's fault is classified `source-transient` (its record is silent since 09:03). The `Cannot find module '{root}...'` pattern already covers it. Installer-side tolerance was not added: the readiness gate (`readyReplicaBacklogV1`, 2000 events, 180 s freshness) is the intended hold. Gap noted: a stale attestation or a backlog under 2000 events lets a stage run on an incomplete tree.

## Verified by
- `repo test-file .../🧱️source-transient/🟦️.ts`: 4 pass, 0 fail (python oracle included).
- `node verification/🟨️.mjs` on this host: prints the dispatcher path, exit 0; `registryHandoffRefusedV1` import resolves.
- `repo typecheck --local` on mcp installation `🟦️.ts` + verification `🟨️.mjs`/`🟨️.d.mts` (5 files, 3 importers): 0 declaration drifts, 0 errors in my files. 2 errors, both in `sidecar/🚦️ready/🟦️.ts(469)` (`readyTreeRetriesV1(input.failure.code)` takes `ReadyCodeV1`, got `ReadyCodeV1 | undefined`): a peer's live edit of that line, not mine (my ready change is JSON only).
- New tests in `installation/🧪️tests/🟦️.ts`, run with `repo test-file` (9 pass, 2 fail):
  - registry-handoff refusal: a stale launcher (English and German refusal text, exit 2) is refused, an accepting command is not, a non-handoff failure is not, and the exact flag `{root,sha256}` is sent. Pass.
  - dispatch error stderr suffix (typescript and esbuild compile of the real function): first non-empty stderr line appended, empty stderr leaves the plain message. Pass.
  - The existing tool-exit row now asserts the full suffix, but its test ("installer retains Original authority...") cannot run: it fails on `Cannot find module '../🔨️build/🟢️green/🟦️.ts'` (the evaluated installer source imports relative to the test dir) before reaching the assertion.
- Failing before and independent of my change: that test, and "stale-repo install wait" (`vector.policy.text` undefined: `🧪️tests/🔁️reinstall/🔣️.json` shape). Not fixed here.
- Still not run: a real stale launcher end to end (the verifier CLI on this host prints the dispatcher path).

## Not done
- Root cause of m10 EACCES; needs a look on the worker (`ls -ld` on the path ancestors).
- Replica gate for stale attestation (see 4).
- Rust launcher/handoff files untouched.

## Install
Native repo binary: no. Bootstrap/verifier (.mjs/.sh) and the ready sidecar schema ride the replicated tree; the sidecar reads the schema at its next restart.

## Follow-up (coordinator: own readyTreeRetriesV1 and the installation tests)
- `sidecar/🚦️ready/🟦️.ts:469`: the call now guards `input.failure.code!==undefined&&readyTreeRetriesV1(...)` like line 446. The ready `🟦️.ts` has 0 type errors.
- Installation test, missing `'../🔨️build/🟢️green/🟦️.ts'`: not moved. The module is at `🔌️mcp/🔨️build/🟢️green/🟦️.ts` and the installer's own import is right; the test evaluates the class source from the test directory, where the dynamic import cannot resolve. The test now replaces the `Promise.all([import(...)])` line with stubs (like its sibling publication test) and passes a `startGraphServiceAfterInstallV1` port. The tool-exit row therefore runs and asserts the stderr suffix.
- Installation test, reinstall fixture: `🔁️reinstall/🔣️.json` no longer carries `policy`; the test now derives the required text/number keys from the Rust sources (`text("...")`/`number("...")`) and checks them against `🧬️schema/🔁️reinstall.json`. The fixture is unchanged.
- Run (foreground): installation tests 11 pass, 0 fail; ready source-transient tests 4 pass, 0 fail.
- Narrow `repo typecheck --local` of installation `🟦️.ts`, its test, verification `🟨️.mjs`/`🟨️.d.mts`, ready `🟦️.ts`: 0 errors in these files, 0 declaration drifts. 16 errors remain in importers: ready test files (`🎯️scopes`, `🗃️store-writer`, `🧮️stage-need`, `🧾️stage-completion`, `🪜️stage-plan`, `🪫️backoff-inodes`) and `🦀️test-rust/🧪️tests`, all bun `expect(...)` overload mismatches (`string | number | bigint | ...` against `string`). They are in other people's tests, not touched by me, and not fixed.

## Follow-up 2 (16 expect-overload errors, back-off tests, ready suite)
- The 16 bun `expect` / typing errors are fixed with typed code, no casts to `any`:
  - `🗃️store-writer`: typed `latestText` helper for the SQLite value.
  - `🎯️scopes`: roots mapped to `[string,string]` tuples.
  - `🧾️stage-completion`: the optional `inodeBaseline` is narrowed first.
  - `🪜️stage-plan`: the SQLite query is typed.
  - `🪫️backoff-inodes`: the abort listener is wrapped.
  - `🦀️test-rust`: rows get `id` for the packages port, readonly argv is spread, `expected ?? []`.
- `🧮️stage-need` was not a typing problem but lost source: `readyStageNeedLearnedMegabytesV1`, `readyStageNeedClampV1` and need-scaled `readyJobsV1` (result-disk-df Addendum 9) were gone from the ready `🟦️.ts` while the schema and test remained. I restored them: learned need clamped to `stageNeedShareBasisPoints` minus the floor, jobs scaled by `need/learned`, and the memory port returns `learnedNeedMegabytes`. Test 4 pass (Python oracle).
- Back-off tests (expected 30000, got 5000): the cause is the line-469 poll. NUD's `readyTreeRetriesV1` now includes `stage-failed`/`stale-launcher`, so every failed-stage back-off was cut to the 5 s source-transient poll even when no tree reading exists. The schema contract (`sourceChangeRetryCodes`: earlier retry only when the replicated tree changed, never before the floor) only needs the 5 s poll when a tree reading exists. The decision now polls for those codes only when `input.tree` is present; `source-transient` polls as before. The main ready suite file (`🧪️tests/🟦️.ts`) passes, 0 fail (it had 69 pass / 2 fail before). No schema/Python oracle change was needed.
- `🧾️stage-completion` "normal loop becomes ready": the real heal port now runs `doctor --grow --json` for `workspace` (workspace is in `healStages` by the image-guard contract), so the fake repo logged an extra line. The test passes a no-op heal port. Passes.
- Narrow typecheck (`--no-importers`, ready `🟦️.ts` plus the 8 touched test files): passed.
- Whole ready suite (85 files, foreground): first run 62 pass / 23 fail files; after the fixes above 6 files turned green (main suite, `stage-completion`, and others), 16 files still fail and are NOT fixed. Groups: stage-runner stall/stale/quiet tests (`🕰️stale-stage`, `🕰️stale-waiting`, `🪢️code-stop`, `🛑️*`, `🤝️*`, `🪜️step-overdue`) expect stalls after ~5 s and get none; handoff/wiring tests in `⏳️tools-grace`, `🏭️plan-producer`, `📤️plan-offer`, `🌲️process-tree`; `🚨️status-invalid` (ENOENT in a scratch store); `🩹️stale-launcher`. One cause seen directly: "A test reached the live repository store of the checkout ... give it a private repository workspace (privateRepositoryWorkspaceV1)". Not investigated further; the list is in `.cache/f/wrk-failed.txt` (untracked scratch).
