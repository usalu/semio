# React browser optimizer preparation

The managed prototype reached renderer engine staging but `repositoryWasmBuildPolicyV1` called `preparedBinaryen` and found no `.toolchain.json` for the pinned Binaryen 130 distribution. Its `wasmPackEnvironment` resolves that optimizer for prototype as well as release. Preparing only `browser-wasm` did not provision Binaryen.

React’s missing-engine preflight now invokes `prepareBinaryen` through `withRepositoryToolingStoreV1` using the existing Original invocation and issued control, following browser compiler preparation. This is the same authenticated owner as WGPU; it verifies the pinned archive and publishes the receipt under the tools store. The preflight remains demand-driven and before engine staging. Files changed: `🎛️commands/🛠️dev/🎮️playground/🟦️.ts`, `🕸️tooling/🟦️.ts`, and `🕸️tooling/🟦️.test.ts` under that playground.

The focused regression first failed for the missing optimizer action (run `20261221T125411138Z-4864-1027z5`); after the change the tooling and capacity suites passed 8 tests (run `20261221T125500949Z-6444-094ker`), including refusal propagation and same-Original control. Actual download, tool receipt publication, and renderer compilation remain to be verified by the authorized normal React startup. No compile or installer was started for this change.

## Pinned release redirect

The managed retry reached the admitted Binaryen owner but returned 302 because the authenticated fleet cache transport intentionally does not follow redirects, even for upstream requests. A read-only HEAD of the pinned release returned destination origin `https://release-assets.githubusercontent.com` (run `20261221T125850958Z-13154-j1ok28`); no signed redirect URL was recorded.

The Binaryen owner now uses the normal fleet content-addressed lookup and authenticated cache transport, but dispatches only its exact declared release URL to a separate GET with manual redirect checking. It permits one HTTPS redirect to the observed GitHub release asset origin, forwards no credentials, and asks the underlying fetch to reject additional redirects. The existing pinned archive length and SHA-256 verification remain in force. Changed `⚡️caching/🚀️bootstrap/🛠️tools/🕸️wasm/🟦️.ts` and added `🧪️tests/redirect.test.ts`. The focused test failed before implementation (run `20261221T125932236Z-14140-oco3r4`) and passed after it (run `20261221T125955961Z-14608-qffqww`), testing trusted destination, no forwarded headers, and hostile or missing redirects. Full receipt publication remains to be verified by the normal React startup.

## Managed wasm-pack

After Binaryen receipt publication, renderer source admission completed and the normal build failed because `wasm-pack` was absent from PATH. The `browser-wasm` dependency group installed wasm-bindgen but not wasm-pack; even the `wasm` group’s stable managed copy was not selected independently from the bindgen directory.

The browser group now invokes the existing pinned wasm-pack Cargo tool provisioning and mirroring owner. The WASM policy looks up the stable managed executable under the Rust partition and verifies its pinned version before selecting it, independently of `SEMIO_TOOL_WASM_BINDGEN`; existing workspace or PATH fallback remains when the managed file is absent. Updated native-dependencies command fixture to match. Changed `⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts`, `🏃️process/🕸️wasm/🔣️policy/🟦️.ts`, `⚡️caching/🧪️tests/🧫️fixtures/📦️native-dependencies/🔣️.json`, and added `🏃️process/🕸️wasm/🔣️policy/🧪️tests/wasm-pack-managed.test.ts`.

The initial selector test failed before implementation (run `20261221T130520185Z-24376-k5l89u`); afterward the selected resolver, actual group selection predicate with SQLite oracle, and existing retained-bindgen tests passed (run `20261221T130634956Z-26380-82pn7i`). Real pinned installation and the renderer build are pending the normal managed retry.
