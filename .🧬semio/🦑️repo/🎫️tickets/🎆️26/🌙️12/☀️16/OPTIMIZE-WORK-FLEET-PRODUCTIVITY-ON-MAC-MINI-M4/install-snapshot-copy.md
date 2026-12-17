# Install snapshot copy: 196608 files / 19 GiB

## Where
`captureFrozenRepoReleaseSourceV1` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/checkout.ts`) calls `captureCheckoutSnapshotV1` (`🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts`); the progress line is the schema text `progress` ("Snapshot {phase}: {files} files, {mebibytes} MiB.", every 4096 files).

## What was copied and why
Scope = `closureRootEntries` (🧰️framework, 🌎️hub, ✏️s, Cargo/bun files) with `.git`, `target`, `🗑️generated`, `node_modules` (linked) skipped. Of 199k files / 19.5 GiB:
- 185k files / 1.7 GiB are tracked sources.
- 14k files / 17.4 GiB are gitignored build outputs: `📦️packages/*/dist` 14.2 GiB (278 wasm, rlib), `🔌️plugin-modules` 1.7 GiB, `🧩️extension-modules` 0.6 GiB, `.venv` 0.26 GiB, `pkg` 0.13 GiB.
The old filter `generatedOutputLinkDirectories` dropped only symlinks named `dist`; the real output directories were copied. No source `include_bytes!`s them, and no tracked file lives under them.

## How
`copyFile(COPYFILE_FICLONE)` per file (APFS clonefile / Linux FICLONE, else byte copy), then SHA-256 of every destination file (reads all bytes), plus a stable-tree observation of the 200k files. Lands in `SEMIO_LAND_CACHE` / `.cache/o` (same volume: clones are free; a different volume gets a physical copy of all 19.5 GiB). Reuse exists (step record, warm reuse, retention 3) but only when the whole tree is byte-identical, which a churning shared tree rarely is.

## Fix
- Schema: `Protocol.generatedOutputDirectories` (segment shapes, `*` = one segment).
- New `🚫️generated-output/` (`generatedOutputDirectoryV1`, vectors `🧪️tests/🔣️.json`, Python oracle `🧪️tests/🐍️.py`, test `🧪️tests/🟦️.ts`).
- `omitGeneratedOutputLinks` renamed `omitGeneratedOutputs` (all callers, receipt selection schema): it now also drops those directories. Callers that never set it keep full copies.

## Measured on g1-server (snapshot capture only, settle off, tolerant, warm page cache)
| | files | MiB | seconds | observations |
|---|---|---|---|---|
| before (flag off) | 199238 | 19548 | 151.6 | 3 |
| after (flag on) | 188226 | 2516 | 130.8 | 2 |
Bytes read/hashed and, off-volume, bytes written drop 7.8x. Wall time drops only 14% here because APFS clones are free and 188k-file tree walks dominate; cold cache and non-clone volumes gain much more.

## Open
- 188k files remain; the install's true closure (`request.closure`) would cut the walk further but needs the compiler's declared inputs.
- `🪞️clone/` reads `Protocol.const.clone`, which the schema does not declare (peer work in flight); the capture does not use it yet.
- Peer breakage unrelated to this change: `observeCheckoutSourceDigestV1` export missing, failing `exact-capture` and `portable-bindings` tests.

## Tests
`bun test ./🚫️generated-output/🧪️tests/🟦️.ts` 2 pass; `schema-contract`, `dependency-binding-stage`, `churn-tolerant`, `copy-cancellation`, `seal-cancellation` pass.
