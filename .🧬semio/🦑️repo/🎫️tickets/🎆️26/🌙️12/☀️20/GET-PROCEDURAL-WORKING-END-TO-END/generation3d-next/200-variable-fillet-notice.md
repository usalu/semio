# 200: the variable fillet notice reaches the flow operator

Applies on stacks B, C, D. Nothing compiled or run; the patch applies with `patch -p1 -F0`.

Cause: both roads of `brep.solid.filletVariable` dropped `blend.variable-shared-corner`. The direct `evaluate` used `fillet_variable_sync` (through `run_single`), the stepped plan used `operated` instead of `operated_noticed`. There is no certified retained job for this operator.

Change: `FilletVariableSelected` uses `run_operation_noticed_sync`; its plan uses `operated_noticed`.

Other users of `run_single` (read, not run): the only flow operators that reach it are offset face, thicken, extrude, revolve, sweep, pipe, loft, helical sweep, convex hull, patterns and defeature. None of their jobs overrides `notices()` with something to say, so nothing else is lost there. Blends, shell, draft, offset, section, split, booleans, compound cut and holes already use a noticed road. The kernel trait methods (`fillet`, `shell`, `draft`, ...) still return a bare handle: a future consumer of them would lose notices.

Tests: `📣️retained-notices.rs` (direct and retained, fixture `🔣️variable-fillet-notice.json`), oracle `📣️variable-fillet-notice.test.ts` (Manifold hull of eight balls).

Verdict needed: flow brep `retained-notices` test, `bun test` of the oracle. The row with one radius at shared corners exercises `ball_surface` with equal radii, which no earlier law covered.
