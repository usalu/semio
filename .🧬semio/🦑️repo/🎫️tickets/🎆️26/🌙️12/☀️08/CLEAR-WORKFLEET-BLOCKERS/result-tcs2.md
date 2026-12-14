# TCS2 result: typecheck of the repo product, measured by slice

## Slice table (checked errors, test and script files of the named folders)

| Slice | Errors | Duration | State |
|---|---|---|---|
| cli | 4 | 91 s | fixed |
| launcher | 7 | 28 s | not fixed |
| shared-worktree | 139 -> 67 | 29 s / 102 s | partly fixed, not re-measured after the last edits |
| module batch 1 (tree, dashboard, tickets, goals, test-runner, workspace, client, metrics, model, statutes, todos, events) | 34 | 47 s | fixed except re-measure |
| module batch 2 (mcp, search, graphql, native, server, codebase, languages, move, contributors, providers, test, lint, yaml, hooks, identity) | 1 | 96 s | fixed |
| library: laws, network, styling, authoring, builder, generator | 0 | 81 s | clean |
| library: development, catalog, ownership, packages, projection, transactions, discovery, dependencies, ui | 22 | 75 s | about 15 fixed |
| library commands without dev | 2 | 95 s | fixed |
| build/graph | 1 | 53 s | fixed |
| build/remote-execution | 7 | 80 s | not fixed |
| build/resident | 5 | 91 s | not fixed |
| build/tools | 11 | 74 s | 3 fixed, 8 left |
| build/remote-cache | 6 | 58 s | not fixed |
| build host-capacity + inputs + observation | 35 | 87 s | not fixed |
| build graph-state, land, snapshot, source, test-file, sealed | 60 | 56 s | not fixed |
| caching/bootstrap | 19 | 109 s | casts applied, not re-measured |
| caching/cargo | 72 | 86 s | 5 casts applied, rest is missing product |
| caching/storage | 35 | 166 s | about 14 fixed |
| process host-capacity tests backfill-horizon (coordinator request) | 2 | 8 s | fixed, tests 7/0 |
| commands/dev (cut, birth, playground) | unmeasured | | needs generate and graph service, which flapped |
| whole library folder in one call | no result | 1655 s | died exit 2 (snapshot lock busy, cas partition at 390 MiB free) |
| build-rest, caching-rest, other-lib | unmeasured | | exit 2 "capacity ledger row of newer format 9", retried once with the same cause |

## Done
- Retargeted drifted tests and `.d.mts` declarations (cli, green, retirement, release, dispatch, scenario-selection, mesh, entry, healer, witness, failure-tail, storage budget tests).
- Production: `GUARDS_DUTY_PERCENT_V1` and guards-duty scheduling in `shared-worktree/attest/` for the committed test.
- backfill-horizon test: `startMs:1` on both waiters.

## Verified by
Tests run and passing: green 9/0, checksum-origin 1/0, cut-current 4/0, scenario-selection 8/0, retirement 2/0, backfill-horizon 7/0, guards-duty 1/0. Typecheck re-measures only where stated in the table.

## Not done
- Zero errors: not reached. Many slices above are unfixed or not re-measured.
- Missing product (needs decision or implementation): cargo unit-cache symbols (`laneLearnedBytesV1`, `requireLaneFitV1`, relocate/relayout, cargo gc refusals, pins, reservations), `resolveHeldV1` and `held` status in the replica deletion-guard, `sliceUnmeasuredBookingV1`, `sliceSilentV1`, `traceOptionalPublicationV1`, `sealedCanaryTransientV1`, `nxAuthorizerTransientResolutionV1`, `repositoryPartitionBaseDirectoryV1`, `patchLiveOmit`, authorizers entry-sites exports (reverted by replica; owner must re-apply).
- Not mine (process module, TFI): host-capacity `backfilled` reason union, native storage events.
- Tests not run for: release, dispatch, journeys driver, shared-worktree `.d.mts` edits, caching casts.
- Measurement problem: `repo typecheck` over many folders fails with the exec capacity ledger format 9 vs 8 until the installed generation is refreshed.
