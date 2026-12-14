# Task cache replays a hit whose outputs are gone (2026-12-13)

Conclusion: no defect found, no source file was changed (nothing to revert; no backups were needed).

- The silent 3 s exits come from the coordinator running with `SEMIO_REPO_SEAL=promote`. By design that promotes the sealed snapshot and runs nothing (see `🏛️sealed/README.md`, `run.json` shows only "Sealed snapshot" lines).
- The task cache itself already honours the rule: the `component` target declares `.🧾️store/component.json` as its output. `withStoreReceiptsV1` runs after the backend run in the nx, bazel and semio backends. It re-executes the task uncached when a receipt entry is absent or changed. A read-only probe of the existing receipt for `semio-hub-note-component` against the recreated products image returned `invalid` (all 5 entries `absent`, including `component-models/.../head.json`), so a real run would repair it.
- Not verified: the repair path end to end, because builds were off limits and the graph slice pool was occupied.
