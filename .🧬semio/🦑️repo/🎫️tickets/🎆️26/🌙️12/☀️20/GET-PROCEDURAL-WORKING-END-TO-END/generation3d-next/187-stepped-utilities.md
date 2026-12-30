# 🪜️ 187: stepped sew, heal, validate

- `SewJob` (one face per step), `HealJob` (one vertex, then one validation unit, over a body copy), `ValidityJob` (P2 chunked validation, scoped). `sew_faces`, `heal_solid`, `validity` and the engine `*_sync` forms drain them.
- Engine `BrepQueryJob` (`⏱️operation-jobs/🔭️queries`), flow `🛠️operators/🛟️direct-route/🔭️query`.

Changes of behaviour: sewn surfaces are now copied, not shared, with the source faces; validation is scoped to the shape.

Limits: heal and validate copy the whole body at admission (one turn); sew snapshots all faces at admission; heal's ownership check is one unit.

Nothing compiled; Node oracle passed. Tests: `utilities_run_in_stages`, `stepped-utilities.test.ts`, existing sew/heal/validity tests.

Reviewer: `Send` for `BrepQueryJob`; `step_scoped` findings equal `validate_body` filtered by reach; heal tests with refusals leave the body unchanged.
