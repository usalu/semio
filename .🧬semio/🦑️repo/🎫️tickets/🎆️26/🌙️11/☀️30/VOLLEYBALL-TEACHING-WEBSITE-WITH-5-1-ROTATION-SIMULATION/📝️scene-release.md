# Player Rendering in the Release Build

The Vite player loader compiles each staffage player into the neutral model format on the developer machine or build host. The site fetches the selected discipline’s compiled figure, tessellates it and bakes the 60 Hz clip and mirror tables. It retains the authored materials, travel, joint channels and sampling rate. Courts, ball assets and the net continue to use their existing loaders.

| Local measurement | Indoor | Beach |
| --- | ---: | ---: |
| Authored player JSON | 6.38 MB | 2.18 MB |
| Release player JavaScript | 2.30 MB | 3.45 MB |
| Gzipped release chunk | 0.74 MB | 0.97 MB |
| Source compilation moved to build (Bun) | 2.41 s | 2.64 s |
| Remaining tessellation and clip bake (Bun) | 0.75 s | 0.85 s |

These CPU timings are one local run with all authored clips and all mirrors. Browser download, canvas creation and prop loading are outside the timing. Beach’s neutral animation document is larger than its authoring file before compression. Both player modules remain lazy. A release build finished in 5.49 s with the capacity-admitted Vite runner, and a dev server returned each compiled module over HTTP.

The figure-sampler test validates the compiled payload against JSON Schema using Ajv. A JSON round trip preserved the original and mirrored clip tables and all surface identities. The transformed hand point agreed in three.js to within one micrometre. The sampler suite passed 28 tests. Both TypeScript projects typechecked.

The current renderer already paints the indoor court terracotta with a teal free zone, and the beach court uses sand and contrasting tape. The camera uses the net category, and the choreographer selects authored locomotion from the velocity in the player’s frame. These observations supersede the corresponding limits in the original integration note. The rendering changes do not constitute a new measurement of foot slip for each locomotion clip.
