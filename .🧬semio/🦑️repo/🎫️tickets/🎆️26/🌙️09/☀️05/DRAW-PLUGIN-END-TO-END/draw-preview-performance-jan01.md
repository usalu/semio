# Draw preview performance and release evidence

## Picker and sampling

The native picker reuses bounded PNG thumbnails across projections. The cache matches the exact decoded raster owner and holds a weak reference to its pixels. The encoded PNGs use a 32-entry, 128 KiB per-render-thread budget. Fill and stroke controls share the same PNG and still require the current scene, matching asset ordinal, and exact asset ID. The native regression covers same-owner reuse, different same-sized pixels, raster retirement, and eviction. Its managed test request was pending at the last observation.

The Rust and TypeScript samplers now prepare column positions once per preview and preserve the existing premultiplied-alpha math. The shared TypeScript fixture suite passed all three tests with 12 assertions (`20270101T071803639Z-42924-45w7zr`). The controlled Bun benchmark compared the current source against HEAD over identical sample callbacks and checked equal RGBA output for four cases at source sizes up to 16,000 × 2,400. Median time for 128 previews was 106.42 ms, down from 235.67 ms, across five alternating batches (`20270101T071803628Z-42916-4fsfam`). This measures the TypeScript sampling loop on this machine. Native execution, UI latency, and signed browser behavior require separate verification.

The [cache review](pattern-picker-cache-review.md) identified render accounting that still needs controlled ownership. The cache currently generates a bounded PNG on a render miss and prunes dead weak entries on later lookups. The [mounted delta audit](mounted-pattern-delta-audit.md) found that the existing delta path cannot carry the raster scene's JSON and frame lane safely into a style revision. A safe fast path requires a new publication bound to the revision and verified raster custody.

## Large originals and native document intake

The TypeScript owned-scene job verifies the checksum and decodes base64 in bounded, granted turns. The funded original is transferred into scene-plan custody and released after the last dependent asset retires. The scene tests passed 133 cases, owned/replacement tests 13, and all-fields tests 6. The synthetic 1,048,667-byte SVG pass-through fixture used 6,279 one-unit turns with a measured maximum of 1.323 ms on this machine. The synchronous metadata probe and pixel-decoder stock remain separate performance limits. Exact receipts are in [bounded original decoding](ts-scene-bounded-original.md).

The framework's typed member opener now exposes a paid verifier phase and the Draw Layout member binds the shared 256-byte asset checker. The native tests were submitted and did not return a verdict. The [typed member audit](draw-typed-member-release-gate-audit-jan01.md) distinguishes resolved source inclusion from native linking and runtime coverage, and records the remaining localized diagnostic and mid-verification cancellation evidence. The Draw source policy adds the four paths already present in prior producer source custody. Layout's own registration belongs to its separate release.

## Release gate

A shared manifest gained an already-resolved `semio-framework-replication-mutation` edge. Draw's artifact and bridge locks, the plugin workspace lock, and the two Layout locks now record the matching dependency. Draw limits passed with zero overages (`20270101T072125624Z-10606-d9wvjk`). The changed Rust files have no new grammar diagnostics in the scoped audit (`20270101T071932717Z-57826-hiyqnh`). Release source policy passed six checks (`20270101T072045192Z-56400-rmk49q`). These checks do not replace Cargo locked resolution or native tests.

Native and Vite release producers and their staging, signed acceptance, and Pages promotion watchers were confirmed alive at 07:22 UTC (`20270101T072215957Z-78166-43faht`). The Pages checkout holds the prior preview. No commit or push was performed.
