# 📏️ Measuring the retained kernel memory grants

`190-grant-measurement.patch` applies on the 97f state (`patch -p1`; not in `apply-all.sh`). Parses, never compiled or run.

## The quote under test (`〰️analytic-curves/🧮️kernel-adapter/🦀️.rs`)
| Quote | Formula | Constants |
|---|---|---|
| unit capacity | `clamp(4 × held, 1 MiB, 16 MiB)` | `UNIT_BYTES_PER_HELD_BYTE`, `_FLOOR`, `_CEILING` |
| unit release | capacity + peak held | |
| close release | 1 MiB + peak held | |

`held` is requested minus released, summed over the job's kernel units. All factors are guesses.

## Operations
`fillet`, `chamfer`, `filletEdges`, `chamferEdges`, `shell`, `offsetSolid`, `draft` (all `brep.solid.*`), `brep.surf.planarFace` (warped loop).
Not covered: `chamferAsymmetric`, `filletVariable` (direct path only), `offsetFace`, `thicken`, `planarFaceWire` (retained paths unchanged).

## Models
Prisms: regular N-gon, radius 10, extruded 3 (F = N+2, E = 3N, V = 2N).

| N | faces | edges | default run |
|---|---|---|---|
| 16 | 18 | 48 | yes |
| 64 | 66 | 192 | yes |
| 256 | 258 | 768 | yes |
| 1024 | 1026 | 3072 | yes |
| 4096 | 4098 | 12288 | `SEMIO_GRANT_SIDES=4096` |

- Each N: all seven solid operators. Edge operators take one vertical edge; draft takes all side faces; shell is closed.
- Fillet-all and offset are also cancelled at `operand-copy` and `result-publication`.
- Small: box 2×3×4 with oversized fillet (6 faces), cylinder fillet and offset (3 faces), warped quad (1 face).
- Crowded: fillet-all at the smallest N beside 64 unrelated 18-face prisms; its bytes must match the uncrowded row.

## Recorded per step
Output is tab-separated, one `GRANT` line per case and phase, holding the worst unit of that phase:
`units, quotedCapacity, allocated, grantedCapacity, quotedRelease, released, heldBefore, maxMicros`.
- quoted: `next_step_demand` read before the turn.
- allocated / released: gross bytes from the allocator observer (realloc counts the new size).
- granted: 1 GiB, deliberately far above the quote, so an overrun is recorded instead of refused. A real host grants at most what its stock has left.
- `CLOSE` (worst close quote and release), `END` (done, cancelled, failed, refused, stalled), then `NEEDED` (floor, factor, largest unit), `UNFINISHED`, `VIOLATION`.
- `NEEDED factor` and `heldBefore` treat a unit quoted at 1 MiB or more as a kernel unit. They are a reconstruction of `KernelRun::held`, not a reading of it.

## Run natively (cheaper, do this first)
No served build or browser needed. Apply the patch, then run these Cargo arguments through the repo's Cargo tool (`repo` binary or MCP `cargo` / `test_rust`):

    test -p semio-s-plugin-flow-brep-tests --release --test retained-notices grant_measurement -- --ignored --nocapture

Start with `SEMIO_GRANT_SIDES=16,64`, then the default, then `4096`. Redirect the output into the ticket's `🗑️generated`. If a small size already fails, fix that before running larger ones: kernel time probably grows faster than N.
Native is 64-bit, so bytes should be at or above those of the wasm32 guest. That is a safe bias for sizing a quote, not a browser measurement.

## Once the first build serves
The page exposes no allocation figures, so this checks behaviour only.
1. In generation3d, wire `brep.curve.polygon` (sides N, radius 10) → `brep.solid.extrude` (vector 0, 0, 3) → each operator. Use N = 16, 256, 1024.
2. Per run record: completed / stalled (stays `Working` with no unit progress) / failed (diagnostic text), wall time, last phase shown, whether cancel returns, guest memory before and after.
3. Repeat the N = 256 fillet with several other solids in the graph, and ten times in a row (stock succession: 64 MiB stock, floor 4 MiB, low water 16 MiB, no new stock while a job is outstanding).
A stall means the quote exceeded what the crossing had left; a failure inside a unit means it allocated more than the grant. Match the phase against the native table.

## Pass criteria
1. No `VIOLATION`: every unit and close turn stays within its capacity and release quote.
2. No quote above 64 MiB (the self-issued stock).
3. No `UNFINISHED`: every case ends `done`, cancel cases end `cancelled`, the job retires. A typed geometric refusal (likely candidates: fillet of a 4096-gon) is not a grant fault; record it and change the row's amount.
4. N = 16 quotes stay at 1 MiB, so headless (`HEADLESS_GRANT`, 1 MiB) advances. Larger sizes quoting above 1 MiB will wait forever headless; record the first N where that happens.
5. Crowded bytes equal uncrowded bytes (within 5 %).
6. Browser: no stall and no grant failure up to N = 1024; cancel returns within one unit.

## If a quote is wrong
| Observation | Change |
|---|---|
| unit over 1 MiB while `held` = 0 (admission, certified refusal) | split that unit; raise `UNIT_BYTES_FLOOR` only if splitting is impossible, since it breaks the 1 MiB headless case |
| `allocated / heldBefore` > 4 below the ceiling | set `UNIT_BYTES_PER_HELD_BYTE` to 1.25 × `NEEDED factor`, rounded up |
| unit over 16 MiB in `operand-copy` or `result-publication` | lower `COPY_SLOTS`, or reserve arenas in separate steps (growth of one large arena is one allocation) |
| unit over 16 MiB in planning, an algorithm phase, face loops or handle registration | stage that unit in `⏱️operation-jobs/🪜️staged` or its algorithm job; raising the ceiling only moves the limit |
| raising the ceiling anyway | release quote is capacity + peak and must stay ≤ 64 MiB |
| release over quote | quote release from gross bytes held by the working copy, not from net `peak` |
| peak near 48 MiB | release the working copy over several close turns |
| every unit far below 1/8 of its quote | lower the factor; this only reduces waiting on small grants |

After any change rerun the sizes, then replace the guessed constants' doc comments with the measured figures and the largest face count that passed.

## One body above the 8 MiB answer cap
Not part of the grant sizes above. See "Answer cap" in `../handle-ownership-3d.md`.

`brep.curve.polygon` (sides 16384, radius 10) → `brep.solid.extrude` (vector 0, 0, 3) → preview.

- Expected: 16,386 faces, 65,532 triangles (4N − 4), 49,152 edges, 32,768 vertices, independent of tolerance.
- Computed `tessellate` answer ≈ 12 MB (≈ 747 B × N); the cap is crossed near N = 11,000.
- Pass today: not met. Expected result is a preview phase `Failed` with no reason. After paging: the mesh arrives whole with these counts.
- Unknown: whether the kernel builds and tessellates this prism in acceptable time. If it stalls first, that is a separate finding.
