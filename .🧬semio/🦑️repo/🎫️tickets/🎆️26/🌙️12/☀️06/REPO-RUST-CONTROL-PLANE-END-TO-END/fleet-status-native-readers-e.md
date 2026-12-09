# Fleet Reader Native in Rust (Fork E)

`FS/📥️readers/🌍️fleet/🦀️.rs` reads the fleet fact without a TypeScript child. `🌍️fleet/🟦️.ts` and the child spawning are deleted.

## What is native

- `🪪️identity/🔐️primitives`: SHA-256, SHA-512, hex, base64url, Ed25519 (seed to public key and signature), no external dependency. X25519, HKDF and AES-256-GCM are not ported (see limits).
- `🪪️identity/🔏️signer`: `Signer::load(dir, role)`, `sign(audience, method, target, content, now, nonce)` giving `authorization` and `x-semio-content-sha256`.
- `🛰️fleet/📡️http`: HTTP/1.1 client over `TcpStream` with deadline, cancellation (50 ms poll), size limit, content-length, chunked and EOF bodies.
- Reader modules: `🧭️resolve` (endpoints, scheduler port, local cache-facts copy, cache overlay), `✍️fetch` (credential choice, signed fetch, 401 clock retry), `🧮️assemble` (machines, counters, cache faults, claims, retention, TS key order), `🔑️keys` (blob checks, comparison), `🌳️tree` (treeCode closure digest).

## Vectors and fixtures

- `🪪️identity/🧪️tests/🧫️fixtures/🔣️.json` (node:crypto oracle, `fleet-status-signing-vectors.ts`): hashes, key/signature pairs, three signed requests, targets.
- `🌍️fleet/🧪️tests/🧫️fixtures/🔣️.json` (oracle `fleet-status-fleet-fixtures.ts`): four cases, scheduler table, cache answer and blobs mapped to the TS fact; Rust output is byte-identical.
- Tests: 5 identity, 4 http, 6 fleet reader (plus 3 ignored live dumps).

## Live comparison

TS `readRemoteExecutionFleetFactsV1` and the Rust reader on this machine: same top-level key order, same 14 machines, same scheduler (`http://192.168.178.70:8981`), same cache keys, treeCode equal (`3e5d02ce39b86b20`). Volatile values (load, claims, per-machine `why`/`width`) move between calls.
The closure list (2294 files) equals the TS list; the import scan equals the Bun scan on 1620 of 1621 files (the one left is a `.d.mts`, never scanned in the closure).
Scripts: `fleet-status-fleet-oracle.ts`, `fleet-status-tree-oracle.ts`, `fleet-status-imports-oracle.ts`.

## Limits

- Sealed transport (X25519, HKDF, AES-256-GCM) is not ported: live facts are `trusted-lan`. A sealed fact yields a bilingual named error.
- `https` endpoints yield `Unsupported`; the fleet uses plain HTTP on the LAN.
- treeCode scanner is a light tokenizer (comments, strings, regex literals, type-only imports) used only for files missing from or stale in `.cache/f/fleet-sidecar-closure.json`; it is not Bun's scanner.
