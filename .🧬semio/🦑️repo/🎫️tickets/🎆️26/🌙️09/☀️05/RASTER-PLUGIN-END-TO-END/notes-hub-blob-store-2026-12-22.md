# Hub blob store (slice S3c)

`CAS` = `🌎️hub/🗿️artifact-authority/🧱️chunk-cas`. No client sends blobs, so chunk and manifest behaviour is meant to be unchanged.

## Design against source

- Right: space-partitioned keys, verification on put, a new kind fits `ArtifactCasObjectKey` (BLAKE3 is 32 bytes).
- Wrong: there are **five** backends, not four (memory, filesystem, SQLite, PostgreSQL, Neo4j). All five have blobs.
- Incomplete: the port had no quota, no usage record and no presence query. Added as a second trait.
- Unsafe as written: the directory ledger knows nothing about blobs, so `acquire_artifact_cas_delete_fence` would call any blob unreferenced. `ArtifactCasDeleteFence::permits` now refuses `Blob`, and ownership plans refuse it too (the directory tables only allow chunk and manifest). S11 has to change both.
- Contradiction in section 5: "blobs go only when the document is deleted". Blobs are keyed by space and nothing records which document uses one. Nothing deletes hub blobs, so a space's quota use only grows.

## Interface for S4 (`CAS/🫧️tile-blob/🦀️.rs`, exported from `chunk_cas`)

```rust
let service = ArtifactBlobService::new(state.artifact_cas.clone(), ARTIFACT_CAS_BLOB_DEFAULT_SPACE_QUOTA_BYTES); // 4 GiB, my choice
let grant = ArtifactBlobGrant { space_id: &space_id, may_read, may_write }; // from the socket's `granted` actions
service.missing(grant, &hashes, &context).await  // BlobQuery -> BlobMissing; at most 1024, progress per hash
service.put(grant, hash, &raw, &context).await   // BlobPut -> Ok(true new | false held) = BlobAck, Err = BlobRefused
service.get(grant, hash, &context).await         // BlobGet, one call per hash -> Some = BlobData, None = BlobAbsent
```

- `bytes` are raw. S4 must inflate a deflated `BlobPut` itself, stopping at 65,536 bytes.
- The 64-hash limit of `BlobGet` is the frame decoder's job.
- Faults: `ArtifactBlobFault::code()` and `notice()` (EN, DE): `sync.blob-forbidden`, `sync.blob-size`, `sync.blob-mismatch`, `sync.blob-batch`, `sync.storage-full`, `sync.blob-store`. Cancel arrives as `Authority(AuthorityError::Cancelled)`.
- The hub is domain-neutral, so the quota code is `sync.storage-full` with the sentence of the design's `raster.storage.full`. The client may map it.
- Without `may_read`, `get` answers `None` and `missing` returns every hash. The space comes only from the grant.
- For section 6 admission (does a referenced node exist and have the right length), use `get`.

## Storage

- Usage is charged atomically with the insert: a transaction (SQLite, PostgreSQL with a row lock, Neo4j with a node lock), a mutex (memory), or a per-space `blob.lock` plus a `blob-usage-v1` record that names the pending blob, so a crash is neither charged twice nor lost (filesystem).
- `put_if_absent` refuses `Blob`, so the quota cannot be bypassed.
- **Existing SQLite and PostgreSQL databases** keep the old `CHECK (kind IN ('chunk','manifest'))`: `CREATE TABLE IF NOT EXISTS` does not change it and there is no migration. Blob puts fail there with `sync.blob-store` until `hub_artifact_cas_object` is recreated. The default filesystem backend is unaffected.

## Files

New:
- `CAS/🫧️tile-blob/🦀️.rs`, `CAS/🫧️tile-blob/🧪️tests/🔬️unit/🦀️.rs`
- `🗿️artifact-authority/🧪️tests/🧫️fixtures/🫧️artifact-blob-cas/🔣️.json`, `🗿️artifact-authority/🧪️tests/🫧️blob-oracle/🟦️.ts`
- ticket `hub-blob-fixture.ts` (regenerates the fixture)

Changed:
- `CAS/🦀️.rs`, `🧬️object-model`, `🧮️manifest-codec`, `🔀️store-selector`, `🧠️memory-storage`, `📁️filesystem-storage` (temp/link code split into two helpers), `🗄️sqlite-storage`, `🐘️postgres-storage`, `🕸️neo4j-storage`
- `🗿️artifact-authority/🦀️.rs` (`AuthorityProgressStage::CasBlobExamined`), `🌎️hub/🏗️bootstrap/🌱️artifact-creation/🦀️.rs` (its match arm)
- `🗿️artifact-authority/🧬️schema/🔣️.json` (`ArtifactCasBlobContractV1`, `ArtifactCasBlobNoticeV1`) and the two exports and hash in `🔣️schema-catalog.json` (edited by hand)

No new workspace member or dependency. The authority crate is now about 184 KB in 15 files.

## Run

- `bun test "./🌎️hub/🗿️artifact-authority/🧪️tests/🫧️blob-oracle/🟦️.ts"`: 3 pass. It proves the fixture only: schema, addresses against `@noble/hashes`, and step outcomes against an independent model. It does not touch the Rust.

## Not verified

- No Rust was compiled or run. Names and signatures were read against their definitions.
- `cargo test -p semio-hub-artifact-authority artifact_blob_cas` covers memory, filesystem (through the selector enum) and SQLite. PostgreSQL and Neo4j tests are `#[ignore]`: they need `OS_HUB_DATABASE_URL` or `OS_HUB_NEO4J_URI`, and no server is available here.
- The test must also be followed by the existing CAS and directory tests, and `semio-hub` must be checked for the new progress stage.
- The TypeScript test is not registered in an Nx target. The schema catalog check was not run.
