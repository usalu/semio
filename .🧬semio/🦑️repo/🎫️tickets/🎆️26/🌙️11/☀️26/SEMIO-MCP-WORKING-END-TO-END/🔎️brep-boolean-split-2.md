# Boolean crate split, second pass

## Measurement

The boundary checker counts `activeLines` per file of the cfg-resolved source closure (`readRustSourceClosureV1`, limit 4000). `measure.mts` in this ticket folder calls the same counter through `measureRustCrate`.

| Crate | Before | After |
| --- | --- | --- |
| `semio-framework-3d-brep-boolean` | 4087 | 2809 (70 %) |
| `semio-framework-3d-brep-boolean-arrangement` (new) | | 1289 |
| `semio-framework-3d-brep-construction` | 3305 | 3305 (83 %, under the limit, untouched) |
| `semio-framework-3d-brep-solid-boundaries` | | 769 |
| `semio-framework-3d-brep-boolean-certified` | | 655 |

## What grew

Other agents added about 90 lines to the imprint, arrangement and clip code after the first split. The first split had left no headroom in the boolean crate.

## Split

New crate `semio-framework-3d-brep-boolean-arrangement` in `🔀️boolean/🧭️arrangement/📦️packages/🦀️rust`. It holds:

- the planar-map face splitting (`🧭️arrangement`), together with `Pending`, `EdgeSplit`, `unwrap_to` and `fitted_pcurve`;
- `📌️clip-endpoint-snapping` (moved under `🧭️arrangement/`);
- `✂️scoping-and-clip-curves` (moved under `🧭️arrangement/`).

The three modules only depended on each other plus `Pending` and `unwrap_to`, so the move is a clean cut. The boolean crate imports them directly from the new crate. No re-export shim was added.

Registration:

- `🧰️framework/Cargo.toml`: members entry and workspace dependency entry.
- `📋️build-owners.json`: entry for the new crate.
- `Cargo.lock`: updated by cargo.
- The boolean `Cargo.toml` depends on the new crate.

## Verification

`repo cargo --store=shared --configuration=prototype -- check --manifest-path …/🔀️boolean/📦️packages/🦀️rust/Cargo.toml --tests` passes. It compiles the new crate, the boolean crate and its tests. Only the pre-existing warnings remain.

## Probe

- Run 10 (`🗑️generated/probe-out10.txt`): no more `Source boundary exceeded` (0 hits). The stdio component model build ran about 42 min, behind the memory gate. It then failed with `Preparation custody changed: …/🎟️admission/🧬️schema/🔣️.json`, because another agent edited that file during the build. The probe ended with `PLUGIN_UNAVAILABLE` / `model-build-failed`. Another SIGTERM of the graph service was seen as well (see `🔎️unattributed-sigterm.md`).
- Run 11 (`🗑️generated/probe-out11.txt`, `probe-stderr11.txt`): started at 21:00 with `PROBE_STDERR=🗑️generated/probe-stderr11.txt`. It is still building the stdio component model at 21:23, waiting on the memory gate behind other agents' `graph-plan` jobs. It is not finished, so `artifact_create s.stdio.txt` is still unverified. `flow-e2e.jsonl` has not been run.
