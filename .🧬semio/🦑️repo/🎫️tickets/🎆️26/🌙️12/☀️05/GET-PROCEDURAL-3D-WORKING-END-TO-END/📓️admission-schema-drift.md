# Admission Schema Drift

## Cause

`requireAdmissionSchemaAtManifestV1` compared the schema imported when the module loaded with the schema file next to the selected scheduler manifest, byte for byte after `JSON.stringify`. The manifest is `🎟️admission/📦️packages/🦀️rust/Cargo.toml`, so that file is the live admission schema. The schema file also holds `Policy` (34 KB) and `Messages` (12 KB), which peers edit constantly, and neither is ever sent to the Rust wrapper. Any edit during a long startup or while a server ran killed the process.

The Rust scheduler never reads the schema (its inputs are `Cargo.toml`, `Cargo.lock`, `🦀️.rs` and the process-owner sources), so the schema was only a proxy for "the broker speaks the protocol of the compiler source generation".

## Design

- `🎟️admission/🧬️schema/🔣️.json` names the wire definitions in `WireProtocolV1` (Path, AdmitRequestV1, ProvenanceV1, CachedRequestV1, QueueRequestV1, QueueV1, RecallRequestV1, VerdictV1, RefusalV1, RssReportV1, DoneReportV1, HeadroomV1).
- The protocol digest is the SHA-256 of their canonical form (sorted keys, annotation strings `description`/`title`/`$comment` dropped).
- The selected manifest declares it at build time: `[package.metadata.semio.admission] protocol = "<digest>"`. The manifest is a scheduler input, so the declaration is part of the compiler source generation and its receipt.
- `requireAdmissionProtocolAtManifestV1` (new module `🎟️admission/🔏️protocol/🟦️.ts`, re-exported by `🎟️admission/🟦️.ts`) compares the manifest declaration with the digest of the schema the running code imported. It never reads the schema file on disk. Missing, malformed or unreadable declarations are refusals, and a mismatch is a refusal naming both digests.
- A real protocol change (wire definition edited) fails the live test until the manifest digest is regenerated with `admission-protocol-vectors.py` (ticket folder), which also regenerates the vectors.
- Rust twin: none needed, the wrapper reads no schema; it receives the new generation through the changed `Cargo.toml` digest and rebuilds as usual.

## Files

- `🎟️admission/🔏️protocol/🟦️.ts` (new), `🔏️protocol/🧪️tests/🟦️.test.ts`, `🔣️.json`, `🧬️.json` (new)
- `🎟️admission/🟦️.ts` (old check replaced by the re-export), `🎟️admission/🧬️schema/🔣️.json` (`WireProtocolV1`), `🎟️admission/📦️packages/🦀️rust/Cargo.toml` (declaration)
- `🧩️component-pass/🟦️.ts` and `🧩️component-pass/🧪️tests/📸️scheduler/🟦️.ts` (rename, manifest-based reads)
- `admission-protocol-vectors.py` in this ticket: independent Python `hashlib` oracle.

## Results

`repo test-file` of the protocol test (17 pass) and the scheduler test (5 pass) passed. Scoped `repo typecheck`: see the final report.
