# Sealed partition reader bootstrap failure

Root cause: the promoter spawned the candidate canary and the self-check (`repo leases status`) with the full environment of the promoting process. When that process runs inside a captured run (cargo kernel, source snapshot root) it carries `SEMIO_SEALED_PARTITION_PIN` and `SEMIO_SEALED_DOOR_DIGEST` of a reader registered in another store. The candidate door (`🚪️entry`) adopts an inherited pin before running, and the pin is absent from the promotion's own `partition.sqlite`, so it threw "Original sealed partition reader is unavailable" and the first promotion (no snapshot yet) was blocked.

Fix: `promotionChildEnvironmentV1` in `🏛️sealed/📤️promotion/🟦️.ts` removes both variables for canary and self-check children (a promotion has no invocation envelope).

Regression law: `🧪️tests/🗂️store/🟦️.ts` "a first promotion with no sealed snapshot succeeds although the promoting process inherited a partition pin..." with language-agnostic fixture `🧪️tests/🧫️fixtures/🪪️inherited-pin.json`; the fixture entry fails its `repo` self-check when either variable leaks.
