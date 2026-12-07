# Launcher Source Binding Failure (2026-12-06)

## Cause
- `~/.local/bin/repo` (Go, built Nov 15) predates the neutral-consumer change. Its `ClassifyWorkspaceNamespace` only accepted `binding.Source == endpoint`.
- At 22:55 the TS dependency store relinked `node_modules` to generation `bd2fe91076c1fd4b7dd6`, whose `bindings.json` (version 4, 135 bindings) has `sourceDirectory` under `.cache/b/d/m/consumer/neutral/…`. No binding matched, so `matches != 1` gave "exact managed workspace Source binding required".
- Not a source mismatch. The live Go source (uncommitted, 22:39) already reads `Protocol.const.directory` and `neutralRoot` from the shared consumer schema (`⚡️caching/🚀️bootstrap/📦️dependencies/🔗️consumers/🧬️schema/🔣️.json`, referenced by the launcher workspaces schema as `managed.consumerSchema`) and also accepts `<store>/<directory>/<neutralRoot>/<rootEndpoint>` and its physical path. The TS store uses the same schema constants.
- The Dec 4 launcher in `.cache/b/r/m/published/…/prototype/repo` and `~/.local/share/semio/launcher/bin/repo` are stale as well.

## Tests (already present, both pass)
- Fixture `🚀️launcher/📦️workspaces/🧫️fixtures/🏷️managed.json` rows `neutral-root`, `neutral-wrong-root`, `neutral-wrong-target`, `neutral-duplicate`.
- TS oracle `🧪️tests/🏷️managed-workspaces/🟦️.ts` (Ajv against the source and consumer schemas); Go test `TestWorkspaceManaged` in `🧪️tests/🏷️managed-workspaces/🐹️.go` (13 subtests pass).

## Rebuild
- `repo` build routes were unusable (broken launcher, `repo run` refused outside owner context), so the same canonical overlay used by `runCanonicalGoBuild` was written with `writeCanonicalGoWorkspaceOverlay` and `go build -overlay` was run on `💻️client/🔌️mcp`.
- Installed via an atomic `mv` into `~/.local/bin/repo`; the previous binary is kept in the scratchpad (`repo-old-nov15`).
- `repo test-file --dry-run --lang=en -- <test>` works again.

## Consequence: Frozen Release Broken by the Mid-Run Install (01:11)
- Release jobs call `repo ./📜️script.ts …` (here `job:map-tiles`). They resolved the newly installed launcher, which reads `managed.consumerSchema`; the 21:28 snapshot's launcher workspaces schema predates that field, so `workspaceRelativeMetadata("")` failed with "relative declared workspace metadata required". The job exit 1 is not retryable, so 3 h 45 min of release (puzzle-wasm mid-compile) ended; compiled units stay cached.
- Restarted at 01:13:39 on a fresh snapshot, which matches the installed launcher.
- Clean long-term fix (after the release, never mid-run): a frozen execution binds its launcher. The snapshot receipt records the launcher build digest of its source, and jobs run under a snapshot resolve `repo` from a launcher built from that snapshot (content-addressed under machine state), never from `~/.local/bin`. Installing a launcher must not change running frozen executions.
- Also seen: the Nx task cancels "descendants" by recorded PIDs after exit; the PIDs were already reused by system daemons (nfcd, securityd). Descendant tracking must use process start time or a process group, not bare PIDs.
