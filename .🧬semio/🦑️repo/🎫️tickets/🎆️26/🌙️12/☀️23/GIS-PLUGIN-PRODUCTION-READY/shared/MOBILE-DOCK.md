# Mobile dock touch targets

The mobile ModeDockStack tab selector and close control now use --layout-touch-min for minimum width and height. Desktop sizing is unchanged. The horizontally scrollable tab strip remains in place. Added a 390px Chromium regression covering both target dimensions, desktop close sizing, and overflow.

## Verification

The coordinator tested the rebuilt GIS bundle in Chromium at 390px: map tab and close measured 44 × 44 CSS px; terrain tab measured 58.86 × 44 and close 44 × 44. Neither route showed horizontal overflow.

The focused repo test-file call ran against the pre-fix snapshot: the existing test passed and the new regression failed at the expected 16px tab height. The runner reported that the dock and test files changed since its snapshot, so this is red-phase evidence, not a result on the current code. The post-fix focused Chromium test run passed all 7 tests across 4 files using the registered Vitest runner (run 20261226T145927852Z-12804-t2mhk4). The broader repo typecheck call timed out; its scheduler reservation cleared.

The Pages touch harness now verifies unchanged document scale and scroll offsets, no horizontal overflow, and real center-canvas pixel changes during pan and pinch. Each gesture must change at least 5% of the sampled RGB pixels by 16 levels and exceed twice the measured idle change. The independent Sharp/libvips check on the prior Chromium captures found map pan 38.0%, map pinch 27.8%, terrain pan 89.0%, and terrain pinch 29.8% with the same crop and color threshold. That check validates threshold spacing on the staged Pages runtime. An actual browser run of the new harness remains queued.

At 04:03 UTC the new live Chromium test passed against the actual Pages checkout for both editors at 390 × 844. Map pan changed 33.5% and pinch changed 24.9% of the sampled center canvas. Terrain pan changed 88.0% and pinch changed 30.2%. The browser viewport scale stayed at one, document scroll stayed at zero and the document did not overflow horizontally. Map dock controls measured 44 × 44 px. Terrain's visible dock tab measured 58.86 × 44 px and its close control measured 44 × 44 px.
