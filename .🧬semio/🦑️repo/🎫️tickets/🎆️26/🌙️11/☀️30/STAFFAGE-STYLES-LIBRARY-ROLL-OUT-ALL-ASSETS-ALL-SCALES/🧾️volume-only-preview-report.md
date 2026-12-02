# Volume-only preview proof

The common preview evaluates unavailable-drawing scales with no representation selector and poses the authored styled body through the existing frame and mesh pipeline. Four orthographic axonometric PNGs use the ticket depth rasterizer; their SVG companions embed the resulting raster. The contact sheet contains those views only. No silhouette overlay is produced; stale overlays for that asset and scale are removed. A missing rendition drawing at an authored scale still exits 3.

## Native proof

With `T2` set to this ticket directory, run:

```sh
repo tools exec --light bun -- "$T2/🧰️styled-model-preview.ts" --asset domestic-cat --style manga --scale 500 --out "$T2/🗑️generated/volume-preview-proof"
repo tools exec --light bun -- "$T2/🧰️styled-model-preview.ts" --asset domestic-cat --style manga --scale 50 --out "$T2/🗑️generated/volume-preview-proof"
```

Before the change the first command validated both volume and style, then exited 3 without bounds or views. Afterward it exited 0, reported pose and rest envelopes (maximum axis deviations 1.6% for each), and produced four axonometric PNGs and a contact PNG with zero silhouette PNGs. The drawn 1:50 command exited 0, produced the existing four views, three silhouettes and contact PNG, and reported all three silhouette deviations. Sharp independently read the generated PNGs and confirmed nonuniform pixels and the expected 5 versus 8 PNG counts. A temporary copy of the rendition with its 1:50 drawing removed was rejected with exit 3 and `style-volumes-mismatch`. Proof output and the temporary rendition were removed after inspection.

The volume-only contact sheet now also composes locally with Sharp. With `CHROME=/dev/null`, the earlier contact step exited 1. The updated command exited 0 and produced the five volume-only PNGs without HTML. The reviewed contact sheet shows the white body clearly against a contrasting background in each view. The 1:50 drawing still produced eight PNGs, including its three silhouette overlays.

The registered TypeScript compiler passed a direct no-emit check of the preview script, including its renderer import. The initial repository typecheck had been cancelled during its snapshot capture.
