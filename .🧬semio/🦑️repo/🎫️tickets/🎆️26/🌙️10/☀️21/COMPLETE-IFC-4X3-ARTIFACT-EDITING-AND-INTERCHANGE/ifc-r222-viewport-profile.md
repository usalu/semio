# R222 exact landscape import and viewport profiles

The measurement used the unmodified R222 standalone inventory `68b3fbacd0c269c1410ff3c2b79b766794d41dd462f826a946a6bd9e486feb9a`, Chromium 156.0.8078.4 and the original 2,348,837-byte official Infra-Landscaping IFC. Its SHA-256 is `378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca`. The app SHA-256 was `d58fcc695127a74764eb83bbc812e8a55149075a6cbc3bca4acd6e505baa7e65`. The profile script recreated a source map from ordinary source and verified that the production app bytes matched its source-mapped bundle after stripping only the diagnostic debug-ID trailer. The browser served the original eight production assets and verified the package before and after the test. [Profile script](ifc-viewport-profile.ts)

The existing unprofiled benchmark measured Ready at 1,621, 1,653 and 1,571 ms. First stable drawn frame was 1,720, 1,734 and 1,653 ms. Every first frame recorded 20,190 buffer fills, 42,643 nontransparent canvas pixels and the same repaired-triangulation warning for #752/#761. Exact run `20261229T180803619Z-23981-tjql6f`. Historical R215 Ready and first-stable medians were 1,542 and 1,636 ms; three unpaired samples on a busy machine do not establish a causal timing change. [R215 benchmark](ifc-infra-r215-performance.md)

| Profile trial | Open to stable | Orbit to stable | Open samples | Orbit samples |
| --- | ---: | ---: | ---: | ---: |
| 1 | 1,684 ms | 111 ms | 6,265 | 367 |
| 2 | 1,683 ms | 109 ms | 6,382 | 380 |
| 3 | 1,701 ms | 127 ms | 6,511 | 423 |

With a 200 µs requested CPU interval, opening attributed 910–939 ms inclusive to the diff control runner, 583–619 ms to the native diff preparation stack and 353–356 ms to native shape validation. These are inclusive, overlapping stack totals. Leaf samples for one native-shape validation function were 175–181 ms. Native import processing is the largest observed application stack in this fixture. The orbit placed 21–23 ms inclusive in viewport drawing, 11–15 ms in painting, 3–4 ms in sorting and 0–2 ms in the pick-index method. Each result had 43,188 nontransparent pixels after rotation. Idle, browser internal work, polling and frame publication contribute to the elapsed values. The profiler measures JavaScript thread stacks and does not assign GPU or compositor timings. Exact raw and reduced runs `20261229T181043415Z-68492-dttkvk`, `20261229T181214013Z-93688-fyhilk`.

No ordinary source changed for measurement. The follow-up traces repeated native validation and snapshot preparation before considering an optimization that preserves the trust boundary and exact IFC output.
