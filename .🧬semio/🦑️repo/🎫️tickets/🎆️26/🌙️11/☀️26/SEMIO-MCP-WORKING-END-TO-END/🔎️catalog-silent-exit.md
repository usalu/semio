# Catalog generate: exit 1 without a cause (run 15)

## What happened
Order in `catalog-generate15.txt`: plan 1 answered (`tasks: 2 stale`) -> the run child (`repository:command`, the captured Bun loader started by `executeCapturedBuildSourceV1`) died at its loader with `error: snapshot-changed: {}` (Bun uncaught-error banner, `[eval]:23`) -> `runThroughBreaksV1` replanned (`Planning 1 targets.` / `graph: plan answered and verified`), found the same fingerprint, rethrew the child failure -> `reportRepoErrorV1` rendered the catalog text `execution.child-failed` = `repository:command failed with exit code 1`.

So the exit was not silent in the strict sense, but the cause was an unlocalized Bun banner far above and the final line named neither task, phase nor command. The same pattern is in `describe-build-fresh.txt` (graph-worker variant of the loader).

## Where exit 1 comes from
- `🧭️invocation/🏃️run/🟦️.ts`: `outcome.exit!=="ok"` set `process.exitCode=1` with no output at all (cancelled / shared failed).
- A failed child: `execution.child-failed` only names the label `repository:command`.

## Fixes
1. `🧭️invocation/🏃️run/🟦️.ts`: new `runFailureTextV1`; every failed planned run (thrown child failure or non-ok outcome) now prints a bilingual last line naming the command, the phase (execution, stale of planned tasks, plan answered and verified), and the evidence (exit status, signal, cancelled, error name) before the error is rethrown / exit code set.
2. `📥️source/🔏️closure/🍞️bun/🟦️.ts` (the loader): the snapshot-file acquisition
   - names which check failed in the `snapshot-changed` refusal (`short-read`, `grew`, `moved` with the changed stat keys and before/after/named facts, `digest` with sizes and digest prefixes), so a recurrence identifies the writer;
   - re-reads the file up to 3 times (250/500 ms pause) when it changed meanwhile; the content digest against the expected sha256 is now checked inside each attempt, so only bytes equal to the authenticated digest are ever accepted.

## Root cause status
The loader refused its private snapshot file (spooled in `$TMPDIR/semio-source-*` / farm `image` dir) because a stat/size/digest check differed between open and verification; the native materializer itself verifies digest and stamps (Rust `🦀️.rs`), and a 300-file probe on this host showed no spontaneous ctime change, so the trigger is an external touch under heavy memory/IO load. The new diagnostics name it on recurrence.

## Rerun
See the end of this file (appended after run 16).

## Run 16 and 17
- Run 16: its log was deleted with the ticket's generated folder by another agent; the cause is unknown.
- Run 17: the loader fix held and the new bilingual failure line printed ("Failed: repo run ... in the execution phase (2 stale of 2 planned tasks ...): exit status 1"). The real failure was a task failure: a peer's new crate `remote-cache/status` inherited `semio-framework-schema-validator` from the workspace dependencies before the root Cargo.toml declared it (Cargo.toml:991 now does).

## Proposal (not implemented): manifest gate before the graph read
The run spent about 35 min in the graph read before a plain manifest error surfaced. A fast gate, `cargo metadata --no-deps --offline --format-version 1` (a few seconds) over the workspace, run before the graph read, would fail at once with the manifest error, named in en/de with the offending path. Only Cargo manifests that changed since the last passing gate need re-checking.
