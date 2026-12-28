# 3D section and edges test audit

The current live renderer exports all five helpers imported by `section-and-edges.test.ts`; they are used by the renderer itself. The current targeted suite passes all seven tests with `repo tools exec --light vitest -- run '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧩️component/section-and-edges.test.ts' --exclude '**/.cache/**'`. The Three.js box and plane comparisons remain intact. No source or test change was needed.

Without the cache exclusion Vitest additionally discovers a stale copied suite under `.cache/f/w/0/t`, which fails to import a missing `render-fault.ts`; the file exists in the live checkout. That failure does not represent the live suite. The earlier report of missing exports no longer describes the current worktree.

## Hover and runner separation

`hover-publication-order.test.ts` passes all 8 cases with `repo tools exec --light vitest -- run <exact test path> --environment jsdom --exclude '**/.cache/**'`. The failures under the default Node environment were runner configuration, not a hover regression. The 26 World3dHost test files importing `bun:test`, passed as exact paths to `repo tools exec --light bun -- test`, all pass: 110 tests, 571 assertions. No source changes were needed.
