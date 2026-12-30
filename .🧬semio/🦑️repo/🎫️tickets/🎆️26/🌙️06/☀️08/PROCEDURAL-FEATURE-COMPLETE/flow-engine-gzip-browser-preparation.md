# Historical Flow gzip initializer probe

The ticket-only `flow-engine-gzip-browser.mjs` checks the exact Pages build `026c595a57b0cf6a`, the 35,873,461-byte Wasm SHA-256 `d428542436737802db6c8d5a96f0ea5c87667c7477ebc73a607ba46c5dc158ff`, and the actual 36,337-byte emitted glue SHA-256 `51dc1f12e7106e141990659e26dc50bff5d4f9eef890f5daf3b7c0431a1c22e7`. It transpiles the actual common `compilePublishedCoreModuleV1` TypeScript source in memory. Static no-browser validation passed 20261228T155046475Z-13177-v084a8; Bun's transformed helper retained its ESM export 20261228T155038395Z-12958-xb2yuw; syntax passed 20261228T155019154Z-12237-4295up.

A browser execution streams gzip level 6 directly from the held raw Pages file into a loopback opaque response, with no raw or compressed Wasm file copy. It supplies the existing helper a decompressed extent guard, passes the resulting Module to the actual emitted wasm-bindgen initializer, checks exported memory, `flow_bridge_allocate` and the real surface binding, verifies raw stream hash/size and records the compressed size/hash. The historical Node gzip size (7,026,095 bytes) is recorded for comparison, not assumed byte-identical across compressors. It refuses a raw .wasm request and verifies source identity again. This is a diagnostic of a historical engine and local HTTP representation only; it is not native app, deployed CDN, feature-complete, offline or performance evidence. Browser execution has not occurred in this preparation.

From the semio workspace root, the one existing rooted 1,024 MB owned route is:

`repo './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️06/☀️08/PROCEDURAL-FEATURE-COMPLETE/run-preview-browser.ts' --flow-gzip-probe`

The adapter was extended only to select this ticket probe. No browser, build, product change, historical package edit or Wasm copy was made.
