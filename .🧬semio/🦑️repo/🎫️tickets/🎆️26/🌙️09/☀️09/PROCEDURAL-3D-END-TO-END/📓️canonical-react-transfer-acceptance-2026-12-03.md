# Canonical React Transfer Acceptance

The canonical React journey now runs the mounted `9-export-import-reload` row after the authored examples and roles. It requires the same run ID, owner, serve log, source cut, leased URL, process identity and activation receipt; the lease is checked around the phase. The run has an exclusive transfer directory, a bound identity record and fresh results. Both the round trip and an empty page-error row must pass; missing, stale, mismatched, partial or failed evidence rejects the journey. All inherited `SEMIO_PROBE_` controls are removed from the acceptance children before their required inputs are supplied, excluding substitutions, pins and diagnostics. The first marker deadline also bounds all journey phases.

This supersedes the React separate-transfer instructions in `📓️mounted-runner-invocation-audit-2026-12-03.md`. After starting the fresh canonical serve and setting the same unique `SEMIO_PROBE_RUN_ID`, `SEMIO_PROBE_OWNER`, absolute `SEMIO_PROBE_SERVE_LOG`, `SEMIO_PROBE_SERVE_AFTER`, `SEMIO_PROBE_SOURCE_CUT` and optional `SEMIO_PROBE_DEADLINE` for both commands, run from the workspace root:

```sh
repo tools exec --light bun -- "$T/🔍️canonical-react-watch.ts"
repo tools exec --light bun -- "$T/🔍️canonical-react-journey-watch.ts"
```

The second watcher now owns the transfer phase. It uses `🗑️generated/journey/canonical-react-transfer-$SEMIO_PROBE_RUN_ID` and refuses a preexisting directory.

Focused verification: `repo tools exec --light bun -- test "./$T/🔍️react-transfer-evidence.test.mjs" "./$T/🔍️watch-evidence.test.mjs"` passed 8 tests. These are synthetic acceptance-gate checks, not a mounted browser run; no browser or heavy build was run.
