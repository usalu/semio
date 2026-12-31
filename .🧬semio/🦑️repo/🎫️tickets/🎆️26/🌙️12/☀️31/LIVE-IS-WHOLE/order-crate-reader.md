# 📮️ Landing order: `crate-reader-of-the-gate-stage`

Sum `0120dc8d0a0fb4a65d1855181fcbd90c581f88733b2f4c4793fa38105b52888a`, 4 files. The reader of crates and locks lands ahead of the gate that will use it, so the lock watcher can

## Command, from the root of the checkout

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" crate-reader-of-the-gate-stage --write
```

Dry run at 15:39:20: 0 importer(s) would break; RECEIVERS: nothing new is asked for by a changed file; dry run, nothing written.

## Receiving machines, g1-m03 among them

- RECEIVERS: nothing new is asked for by a changed file
- Readiness: tools stays | crate-reader-of-the-gate-stage
- Read at 15:40:22, records first, then the machine itself.

## Roles that restart on every machine (`restarts-roles.ts`)

- no role restarts

## Files in their order

1. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/🚦️gate/🦀️crates/🟦️.ts`
2. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/🚦️gate/🦀️crates/🧪️tests/🐍️.py`
3. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/🚦️gate/🦀️crates/🧪️tests/🟦️.test.ts`
4. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/🚦️gate/🦀️crates/🧪️tests/🧫️fixtures/🔣️.json`

## Way back

Not needed: only new files.

## Papers

- **What it brings:** four new files, from change-sets: the reader that says without Cargo which crates a workspace holds and which lines its lock lacks, with its two tests and the fixtures. Byte for byte as in `gate-checks-by-carried-source-stage`; change-sets agreed to land it ahead (31 December).
- **Why ahead:** the lock watcher needs it and shall not wait for the mended gate.
- **Effect today:** none. Nothing on live imports it.
- **How far it agrees with Cargo:** at 13:56 it was compared with Cargo over 194 locks of live. Of those Cargo could judge, one was a real contradiction: acoustic, which Cargo refused and the reader called fitting.
- **After the landing:** change-sets gives its two stages with the same files live's sums as bases; it needs the minute.
- **Tested:** its own tests on the light line, 31 December, 15:38: 9 pass, 0 fail. The second reading in Python lies beside them.

## Tests to run on live afterwards

None named.
