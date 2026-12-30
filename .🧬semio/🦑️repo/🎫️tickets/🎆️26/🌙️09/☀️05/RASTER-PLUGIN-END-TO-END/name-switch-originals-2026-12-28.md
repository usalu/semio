# 🏷️ One name for stored bytes: document originals and the hub blob route

**Name:** byte-tree root + size (`ByteReference`), written `<64 hex>:<bytes>b`. Plain BLAKE3 of the whole file equals the
root only up to 65,536 bytes.

## In `second` now (additive, names nothing new)

- `byte-reference/🟦️.ts`: `byteReferenceOf(bytes)`.
- Shared fixture `byte-reference/🧪️tests/🧫️fixtures/🔣️.json`: `names` rows at 65,535 / 65,536 / 65,537 bytes with `root` and
  `plainBlake3` (third-party `@noble/hashes`). TS test 12 pass. Rust does not read `names` yet.

## Prepared, NOT applied: `name-switch-originals-2026-12-28.py <tree root>`

TS and shared fixtures, 8 files: document originals, local original effect, referenced payloads and their transfer, their
tests and the payload fixture (three rows above 65,536 get new hashes). All-or-nothing. Tried in `second` and restored:
21 pass, 0 fail (originals, transfer, HTTP, payload reference). No type check run on the switched state.

## Rust that must land in the same pass (after the first compile of `second`; read, not written)

1. `payload-reference/🦀️.rs` (+ tests): hash = byte-tree root.
2. Hub `put_blob` / `/spaces/{space}/blobs/{hash}`: address = tree root; the payload store's flat hash stays internal, so a
   root → payload binding is needed. Native `🫥️actor-payloads` and its payload-reference test server.
3. `DocumentOriginalOpen` carries `expected_size` (kernel, WIT bridge, host, original ingress); the TS effect reads
   `expectedSize`.
4. Kernel `📦️document-original` selector: the reference line instead of `blake3:`; wgpu original read and its digest check.
5. Layout: `ImageLink.hash`, `committed-image`, `original-body`, `export-tool-job/asset-source` (verifies the flat hash),
   layout fixtures.
6. Hub `document-socket/original-source` and the worker's hub-served original read: verify by tree root.
7. Raster: the `original` command argument becomes the reference line (a5124's code).

## Decision (coordinator, 2026-12-28): two kinds of name, never confusable

- "One name everywhere" covers what documents name: images, originals, models, attached files. These use the tree root and
  size.
- Plugin component files (`linked-read`, generic server `/blobs/{hash}`) stay on their plain hash, checked against the
  digest in their published manifest.
- Requirement for the Rust and TS pass: the two kinds are **different types** in the code, and **each route serves only its
  own kind** (`/spaces/{space}/blobs` document files by tree root; the component route components by plain hash). Not yet
  done, neither in the prepared script nor elsewhere.
- Order with a5124 accepted; the switch stays an all-or-nothing script.
