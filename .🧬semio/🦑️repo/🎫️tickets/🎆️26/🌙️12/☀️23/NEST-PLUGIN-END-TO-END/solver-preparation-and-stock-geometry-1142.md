# Solver preparation and stock geometry

The mounted Nest3D solver now prepares its inventory and search lanes across job ticks, reports a separate preparation stage in English and German, checks cancellation between preparation units, and restarts setup against new committed stock or target inputs when necessary. It uses the same engine preparation as the synchronous constructor. Geometry compilation, warm-layout pruning, individual lane builds and final materialization are still synchronous.

Nest2D Fill Remaining now separates retained stepping from publication. It tracks eligible unplaced copies directly from the engine's best layout while keeping reserved and fixed copies out of the remaining work count. The current Fill Remaining command in both editors still drives the solver synchronously. Its separate retained factory needs measured allocation, progress and bounded retirement, documented in fill-job-audit.md.

Nest2D stock now has editor fields for holes and defect and quality zones. They use the existing validated JSON geometry input. Large lists that exceed the input capacity cannot be displayed in that field.

## Verification

The standalone harnesses with the real solver libraries passed sliced spatial setup, direct and sliced layout equality, resumed planar fill, reservation exclusion, and stale packing inputs. The spatial harness exercised engine setup, not the mounted job. Rust parsing and diff whitespace checks passed. The native regression for live inventory edits during spatial preparation and the stock geometry inspector regressions still need managed execution.

The latest local capacity sample recorded 6,290,919,424 free bytes against the 8 GiB compiler gate. The target Pages worktree was clean during this pass. No fresh native or browser build or Pages artifact was produced.
