# Layout card preview refresh

The mounted Layout viewer now schedules a follow-up render when the first preview publishes an unfinished card. The generic `ArtifactViewer` and `ViewerApp` forward the same refresh hooks already used by the editor. Retained Layout render work carries the refresh requirement until it emits a scene and then requests a refresh for the originating app instance. This keeps simultaneous renders from transferring a refresh to the wrong mount.

The renderer gives every card a turn and publishes the available paint within its work budget. The instance refresh travels through the existing mounted outbox and is acknowledged on admission. The change covers the editor Blueprint, editor Preview and the read-only Viewer through their shared retained render.

The language-neutral SVG fixture puts 9,000 comments before one red rectangle. In the first render the parser consumes its 32 turns of 256 units without reaching the rectangle. The renderer can paint a placeholder. The next render can finish with the rectangle. The mounted viewer test checks that the partial projection requests a refresh only for its own instance, then compares the settled paint with the fixture. The engine regression also interleaves a separate render between partial work and publication.

## Verification

- The native probe compiled the shipped card contract and SVG card job with the pinned Rust compiler. It verified that the job stayed pending throughout the first render budget and that the second pass painted exactly one rectangle with fill `[1, 0, 0, 1]`.
- Saxes independently observed the staged SVG tokens and Sharp rasterized the authored rectangle. The native job and independent rasterizer agreed on its RGBA color. Run `repo tools exec --light node -- <ticket>/layout-card-refresh-oracle.mjs --native`.
- Rustfmt parsed the eight changed Rust files. The scoped `git diff --check` passed.
- The mounted Rust regressions have no completed execution receipt. The test-file MCP timed out after 300 seconds. The canonical Cargo runner completed source generation, then waited 168 seconds for its 2,112 MB reservation before cancellation. The last capacity sample reported a host maximum of 1,142 MB. No mounted test target started. Fleet blocker `g1-m17-373` records the affected verification path.
