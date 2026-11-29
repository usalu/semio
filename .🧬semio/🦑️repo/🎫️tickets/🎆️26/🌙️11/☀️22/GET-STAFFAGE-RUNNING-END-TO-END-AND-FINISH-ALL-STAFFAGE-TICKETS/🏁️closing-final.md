# 🏁️ Closing: Staffage Running End to End (2026-11-29 00:25)

All proofs ran on the final code after the last shared change (MC-LEAK, 2026-11-28 19:40).

## Results

| Proof | Result |
| --- | --- |
| Full multiview matrix, 375 assets (`🧰️matrix/MM/full.sh`, en) | 94,038 cells: 64,869 ok, 1,764 unavailable, **0 fail**; 375 done, 0 failed by name, 0 missing |
| `🧊️model-catalog`, 36 shards of 12 assets (`🧰️closing/final-lane.sh all 12 final2`) | **36 of 36 shards green**. `humans-04` failed twice (`humans-04` and `humans-04b`), cancelled by the warden cap at `sleeping-person`. It passed after MC-LEAK's cure. |
| Every other staffage suite, 128 suites (`🧰️closing/verify.sh`) | **4,798 tests passed, 0 failed** (128 of 128 suites) |

## Cures of closing round 2 (lane reports in this folder)

- **Shared code, kernel:**
  - CX-ID: node id length.
  - CX-FBX: an assimp instance per file.
  - CX-Q: the tessellation chord now falls monotonically with scale.
  - CL-B: `repeat` matrix order, and the bounds oracle leaves out `ground` solids.
  - CL-P: the watertight oracle covers uncapped ring lofts.
  - CX-PM: portable `hypot`.
- **Shared code, GLB writer and flow:**
  - CX-GLB: 8-bit normals.
  - CX-FLOW: instanced flow puffs, 8-segment tubes, welding, short floats.
  - CX-JSON: shared topology primitives, shared buffer views, byte indices.
- **Shared code, multiview check:** CL-CH compares model-space geometry.
- **Assets, cured without weakening any test, budget or rule:**
  - CL-T1: 29 assets.
  - CL-T2: 30 assets.
  - CL-T3: dairy-cow, parent-carrying-toddler, tower-crane.
  - CL-T4: european-beech, parent-with-child-on-shoulders, person-with-guide-dog.
  - CL-T5: horse-chestnut, sweetgum, small-leaved-lime.
  - CL-T6: english-oak.
  - CL-P: pregnant-person.
- **Memory:**
  - MEM-CARVE: 9 test cases no longer load the whole catalog.
  - MC-LEAK: transport keeps one track, clip structure is solved on read, lazy projections. `sleeping-person` dropped from 8.2 GB to a 5.0 GB peak.

## Machine and tooling, own tickets

- `26/11/27/PREVENT-OUT-OF-APPLICATION-MEMORY-PAUSES-ON-LOW-RESOURCE-MACHINES`:
  - the warden counts foreign memory, hands over without gaps, and acts only on live danger;
  - elastic reservations;
  - cargo jobs derived from memory;
  - the MC-LEAK cure.
- `26/11/28/KEEP-GENERATED-FOLDERS-LOCAL-AND-CACHE-CLEANUP-WORKER-OWNED`:
  - the idle ticket-output sweep of the build-agent sidecar had deleted this ticket's `🗑️generated` folder;
  - `🗑️generated` is now local-only, and one worker cleans only closed, unheld outputs, with an audit log.
- `26/11/28/KEEP-THE-BUILD-AGENT-READY-WORKER-ALIVE-WITHOUT-WATCHDOG-KILLS`:
  - the heartbeat is independent of work, and a code change drains instead of cutting;
  - asynchronous store writes;
  - the sidecar suite has 84 of 84 files green.

## For the dev

- **Visible trade-offs**, written into each asset's decisions:
  - coarser oblique 3D on the remodelled trees (lobes hidden in the three views; english-oak up to 50 mm, small-leaved-lime up to 100 mm at 1:50);
  - faceted knobs on the figures;
  - square crane rungs, and blocks for mass markers.
- **Thin margins:** lombardy-poplar 7.98 MiB, city-car 0.06 MB under its budget, european-beech 7.61 MiB.
- **Desktop app diff pane:** it diffs 315k files against `⛳wip` (`277881dca`). `git update-ref` of `refs/heads/⛳wip` and `refs/remotes/origin/⛳wip` to `🐙ueli/⛳wip` would stop that. Agents may not run it.
- **Still open:**
  - routing `repo ticket purge` (Rust) through the local-output worker needs a policy decision;
  - hub wasm finals are owned by the wasm split ticket.
