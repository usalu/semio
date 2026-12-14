# Native 0025 held source and serial driver

The ordinary Native Layout prototype launched with locally managed capacity and `CARGO_BUILD_JOBS=1`. Its sealed cut is `f9d3731f74f4877487eaeda7c2885ce33582bc444723785c9b44ec345696abc1`, 181,089 files, 1,763 MiB, captured in 110 seconds after two observations. The cut carries the exact live AppKit window-number capture and the matching post-ack logical receipt. Their held SHA-256 digests are `c7f4ffa98324708405e0d085a17648f04300d97df54b7abd5eb0d9ca85bbce23` and `a44cabed4dfb0e8fb5905be53399ec0eba3e6ba0f623e7fc67f089a8f97ae8a1`.

The live component owner reported one pass, one component build and zero independent jobs. Its local jobserver explicitly limited one of five slots. At 4.1 minutes the pass reported 3 actual compiler completions and 575 cache restorations, zero components staged. The first 2,484 MB Layout mutation compile from 0023 remains the closest actual comparator.

The rebuilt Darwin observer is 74,096 bytes with SHA-256 `ac10cdab7089a6c1639defa367233e493f3f1df4c6ac6a21a905bc5140e2ea37`. Its genuine non-prompt self-inspection reported screen capture and accessibility permission false. No actual Layout window or physical screenshot was present. [Observation design](NATIVE-CAPTURE-AND-RECEIPT-PREFLIGHT-20261213.md)

## Live exact Cargo graph sample, 14:12 UTC

The active pass owns a 1,142-unit Cargo graph, including 1,124 build-mode units and 18 custom-build executions. Of 901 Cargo compiler-artifact announcements in the sampled JSONL prefix, 689 map uniquely to the plan by package, target, features and reported profile. Another 212 match multiple planned variants whose platform is not present in the event projection used for this check. There were no unmatched announcements and no repeats among the unique matches. This is a conservative evidence join, separate from the driver’s real compile and cache restore counts. The component root has not emitted an artifact. Its Layout app composition remains the one direct dependency without a unique announcement.

## Layout mutation compiler completed, 14:22 UTC

The active one-token pass reached the same Layout mutation unit that stopped Native 0024. The broker grew its aggregate grant from 768 MB to 2,846 MB in four seconds, then to 3,461 MB immediately when measured overhead required another 615 MB. The compiler completed with a 2,560 MB measured peak. Its exact Cargo receipt reported fresh=false and emitted a physically present 233,886,524-byte rlib and 6,611,816-byte rmeta. Compilation advanced to later products. At 36.1 minutes the pass reported 214 compiler completions and 755 cache restores. Neither the final component nor its renderer had been staged at that sample.

## Terminal facade boundary, 14:36 UTC

Native exited 1 after the serial pass reached the actual Layout facade. The completed report contains 1,124 compiler/restore rows, zero staged components and two stage runs. Rust reported 142 diagnostics including five missing direct crate declarations, duplicate trait method `advance_current`, and an incorrect public path to `OwnedClose`. The current facade declares the five existing package owners. The source now puts the method body in the concrete implementation and uses the existing owned receiving type. A focused managed wasm facade check has started. [Exact declaration mapping](native-0025-facade-imports-20261213.md) [Source fix](NATIVE-0025-LAYOUT-OWNER-20261213.md)

## Focused follow-up reached the facade, 14:43 UTC

The ordinary managed wasm `check --lib` for `semio-s-artifact-layout-layout` reached the facade and exited 101. The original missing-extern, duplicate and wrong receiving path diagnostics disappeared. Rust reported 52 downstream diagnostics in three families: missing `LayoutSnapshot: OriginalArtifactPackReceiving` with its call cascades, removed envelope constructor at the hydration caller, and two retirement poll type mismatches. The constructor and poll caller repairs are in current source, and the bounded Snapshot model receiver is in progress. [Owner migration](NATIVE-0025-LAYOUT-OWNER-20261213.md) [Retirement poll](LAYOUT-REPLAY-ADMISSION-REPAIR.md)
