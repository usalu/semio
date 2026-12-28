# Worker readable module recovery

The Vite worker build could not resolve `🏪️store/🌐️browser-store/🧱️readable/🟦️.ts`. The file was restored without modification from g1-m10, SHA-256 `d3ee75fa6c7e6f9d9b50e48597bb1e3da37a8ede97d491d8adbd77d1bc08ca14`. Its importing outbox restore module matched the local source byte for byte, SHA-256 `17c71714af707a53af353d2d037f02580d557078d1d9206e51ec97455989e504`.

A recursive TypeScript import scan from the actual store worker entry traversed 405 local files and found no missing relative imports after recovery. The pinned Bun runtime passed an outbox replay probe for the operation ordinal below and at the storage limit, unrelated record IDs, and the notice channel export. This does not substitute for the full Vite build.
