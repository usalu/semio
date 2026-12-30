# Fixed-anchor semantic wall preview

The opt-in held-preview assertion now requires one nondegenerate world-space segment from each post-anchor sample to share an endpoint within 1e-6 m while the opposite endpoint moves by more than that tolerance. Endpoint ordering may reverse. Baseline segments are excluded; count-before-commit, exactly one committed wall, and one-step undo remain enforced. The scenario remains opt-in pending real simultaneous Plan/World mounting evidence.

The neutral vectors cover fixed anchor, reversed endpoint order, coordinate jitter, disjoint paths, endpoint reversal without movement, tiny movement and translated segments. Additional fixture cases cover a stale band alongside unrelated moving guides, missing previews, premature commit and unchanged counts. Three.js Vector3 supplies an independent distance oracle for the same vectors. Red run `20261230T020508169Z-93241-pd04wx`; green focused and gap suites `20261230T020606591Z-1279-rxo29g`: 32 tests, 155 assertions.

Limitation: the authored World payload exposes segment geometry without a role or gesture identifier. The invariant rejects disjoint guides and a stationary band with disjoint guides, but another moving path that independently shares an endpoint could satisfy it; the test does not claim unique identity of the band. No product edits, browser run, build, or Pages operations.

Current SHA-256:
- `bim-wall-preview.ts`: `b99be85319365bdd8d52978bae296b5aff50a2665118d599b5f7c0d7818c80cc`
- `bim-wall-preview.test.ts`: `15dad699b7c86010600c6f6b6b456292ec79a3e4b828df0cdd4f7ed49c2763d7`
- `bim-preview-anchor-vectors.json`: `44224697cb7871dc393e5db04e1c9bd1859592f51e86a36972357acfeb901821`
