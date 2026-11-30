# Script-path launches and the process envelope

## Finding
- `repo <path>.ts` is handled by the launcher (`🚀️launcher/📦️packages/🐹️go/🏗️entry/🐹️.go`, route `script`): it only maps `--watch`/`--cwd` and hands off to `bun <script>`. It never issued an envelope, and no preload (`bunfig.toml` -> runtime-pin) does either. Nothing in the launcher, routing or door changed in a way that removed one (no diff in those areas since Nov 25; the Nov 29 14:49 edit in `withScriptProcessEnvelope` only wraps the abort calls in try/finally).
- Scripts ending in `receiveScriptProcessInvocation(process.env, ...)` (327 of them, including the OS dev script) have required a parent birth since Oct 10; the guard text is documented in `📓️build-guide.md` ("needs the process birth that the official runner hands down"). The Nov 28 success therefore came from an inherited `SEMIO_SCRIPT_PROCESS_INVOCATION` of an enclosing script process, not from the launcher.
- Directly launchable scripts already open their own root when no parent exists: `runRepoScriptMain` (repo scripts, why `graph-state` works) and `browser-bundle`.

## Fix
- New `receiveOrOpenScriptProcessInvocationV1(environment, owner, run)` next to `receiveScriptProcessInvocation` (invocation module, re-exported by both routing package indexes): receives the parent's envelope when present, else opens a root birth (owner given, no deadline).
- The OS dev script (`💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts`) uses it with owner `os-dev`.
- `receiveScriptProcessInvocation` still refuses a missing envelope (guard unchanged, tested).

## Test
`🏃️process/🧭️routing/📥️invocation/🏃️process/🧪️tests/🚪️script-launch/🟦️.ts` (run with `repo test-file`): a bare environment opens a root whose envelope reaches children; a parent envelope is still received; a real bare `bun --eval` process completes. 3 pass.

## Verification
- `repo <dev script> plugin registry` now passes the guard and completes (`[script] {"owner":"os-dev",...,"stage":"complete"}`).
- `repo <dev script> plugin stdio-pdf-1-7` passes the guard but stops at `Original native caller capabilities required` (`buildPlugins`): plugin builds need the native caller grant that only the official runner issues, so the correct entry is the project target `repo run @semio-tech/framework-os-dev:plugin -- stdio-pdf-1-7` (executor `repo:script`), not a bare path.
- That target was started and stopped by interrupt; in about 12 minutes it was still in the project-graph slice read (host capacity wait, other builds running), so compilation was not observed.
