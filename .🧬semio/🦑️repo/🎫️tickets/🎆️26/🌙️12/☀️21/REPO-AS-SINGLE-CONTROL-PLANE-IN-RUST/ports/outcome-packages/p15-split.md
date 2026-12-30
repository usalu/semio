# P15: who converts what (agreed with sync-ready, 22 Dec)

Free, converted here: graphql/fs-context, closure/materialization, fleet-status/readers (with fleet and context), task-model, remote-cache/status, fleet/http/tls, yaml, stage-run/lock, bench/compare, fleet-status/memory, replica/delete-breaker, shared-worktree/journal (Rust only, its `🟦️.ts` belongs to sync-ready).

Kept by sync-ready, messages included: replica/daemon, replica/engine-follow, replica/engine-sets, replica/native, replica/watcher, shared-worktree/attest. Also not to be touched, not even as an edge without asking: replica/engine, engine-base, engine-refresh, sidecars, shared-worktree/git, tiers, boundary, and the CLI's replica-verbs. native, watcher and engine-sets may come free later.

`fleet-status-stalled` (turn 9b) is rebased by sync-ready on the converted fleet-status.

## Correction from sync-ready (23 Dec)

Not free any more: `🚢️fleet-status/📥️readers/🟦️.ts`, `🚢️fleet-status/🧪️tests/🟦️.ts`; slice 2 also deletes `🚢️fleet-status/🧪️tests/🧫️fixtures/🌳️tree-scope.json`. The Rust files there stay free. If a sentence in one of these TypeScript files has to change, tell sync-ready the lines.

## Base for the final replay (23 Dec)

Turn 5 is live since 00:39:47. The copy is cloned again from the live tree and replayed with `--live 5`. To keep when P13 is merged: `directoryRefused` in the host-capacity schema and the refusal in the capacity and leases commands (`ports/snapshot-lane/refused-capacity.patch`), with its fixture rows `capacity-linked` and `leases-linked`.
