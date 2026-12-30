# Bounded Forms production source preflight

Run `20261229T145358346Z-95267-ai1g0u` used the ticket `site-closure.ts` approximate dependency traversal (646 crates), canonical `readRustSourceClosureV1`, `limitsReadCrateV1`, wasm32 / wasi p2 / panic abort cfg and approximately propagated features. Three prioritized library closures: `semio-plugin-instance-app` 13 files, 254058 bytes (262144 byte boundary, 8086 bytes below); `semio-os-store-engine-derived` 10 files, 147360 bytes; `semio-os-store-backbone` 10 files, 145310 bytes. Both latter have the same 262144-byte limit. No sampled closure exceeded the listed limit.

This is bounded read-only source evidence, not the authoritative full Cargo plan: approximate feature propagation and simple stat totals do not reproduce all admitted source, generated/embedded, or concurrent-edit accounting. No build was started. Run output is retained by repo; no generated payload was written.
