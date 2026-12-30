# First-drawing hot-path assessment (2026-12-29)

The sibling evidence in `SHOOTING-PLUGIN-END-TO-END/production-readiness.md` records 9–14 s to first drawing without a graphics card. Its `drawing-speed.md` records 511 ms median for cold shaded 100k pins on Chromium, and identifies cold baking and surface contacts as remaining costs. These measure different workloads; the latter does not explain the software-rendering delay.

In `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🧊️model/🟦️.ts`, `bakeModel` constructs `[a, b, c]` once per nondegenerate face to weld its vertices. Colored faces additionally construct `[0, 1, 2]` and a map callback for their tint. Replacing these temporary arrays is a narrow candidate, but the JavaScript engine may eliminate allocations and no speedup has been established. No source was changed.

Run the existing measurement after capacity is available, from the repository root (the managed tool acquires capacity):

```sh
repo --language=en tools exec bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/SHOOTING-PLUGIN-END-TO-END/react-drawing-benchmark.mjs --triangles=100000 --repeats=3 pins shaded
```

Compare alternating baseline and candidate runs on the same host, then verify the existing 14-scene SVG identity oracle and TypeScript suite before accepting an edit. On inspection, capacity reported 4,436 MiB available, −162 MiB admitted headroom, six running grants and six waiting requests. A browser benchmark was not started while the native final link waits.

## Isolated bake A/B and change

Two fresh Bun processes used the live baseline and a generated candidate with three ordered vertex checks. Each measured 10 alternating rounds on the same reflected, transformed 99,856-triangle sphere and real cooperative slices. Baseline/candidate medians were 64.30/55.66 ms and 65.22/55.68 ms. These are isolated bake timings, not browser startup timings. Complete baked models compared deeply equal; Three.js independently checked all transformed triangle coordinates. Runs: 20261229T142207852Z-77096-tgx4fz and 20261229T142311197Z-85168-anawai.

The three ordered checks were applied to the model owner, SHA-256 37b862874794800bf7633c3b034c37bb393182b573557ff1521443bfdfb2636a. The existing drawing identity oracle compared 12 pre- and post-change SVGs byte by byte across projections and styles: zero differences (20261229T142337467Z-86602-ug0vst, 20261229T142415335Z-88373-04nbev).

Bun parsed the modified TypeScript. The managed typecheck did not return after more than three minutes and was cancelled; no typecheck result is claimed. Generated A/B scripts and SVGs were removed after the checks.

The independent isolated strict TypeScript check on the exact modified model source completed successfully through the repository governor (20261229T143436962Z-12360-aw3oy9). The earlier managed project-wide typecheck was cancelled while waiting for capacity. The isolated check validates this model module and its imported types.
