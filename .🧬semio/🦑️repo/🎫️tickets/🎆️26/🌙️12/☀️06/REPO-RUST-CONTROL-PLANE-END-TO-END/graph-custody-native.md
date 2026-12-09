# 🔐️ Native Graph Custody (2026-12-06)

## Result
The native producer now publishes into the graph custody store with the protocol of the original writer. Status of the four asks:

1. Custody writer: done and verified on a scratch store with the TypeScript readers; the switch to the real store is described below under "Real store".
2. Warm re-seal below 2 s: done (about 1.0 s measured, 1.1 to 1.4 s on a loaded machine).
3. Native `repo reset`: custody half done (handler `graph_reset::try_run` in the catalogue, `effect` kept); the tool-local state still resets in the retained command.
4. TS deletion: only `🕰️generations/🗜️packed-documents` was dead (no importer anywhere); everything else the Nx/Bazel backends and the TypeScript readers still import.

## What is written, and how (`🏭️native-producer/custody.rs`, `seal.rs`, `facts.rs`)
- Scope lease `build-graph-state:<store root>:scope:<bucket>` (bucket of the scope `sha256("semio-graph-generations-v1")`, 4096 buckets from the inputs schema), exactly the resource the TypeScript builders queue on.
- Structural slice claim in `generations/s`: claim document (ticket, state waiting/held, holder), `.progress.json` side document, lease `graph-custody:<generations>:<token>`, admission lease `graph-custody-admission:<generations>`; dead claims are collected, a live claim makes the writer wait (progress line, cancellable), a ticket in `.ask.json` older than the grace deposes the writer before the pointer swap.
- Documents are content-addressed: owner fragments and global in `o/<sha256>.json.br` (stored-block brotli), the **binary fact index** `x/<sha256>.facts.br` (`SFI1`, rows = the config file digests per owner, one class per owner), manifest `m/<sha256>.json`. Existing leaves are skipped (warm run writes nothing).
- Member index: one light row per new leaf appended to `generations/members.jsonl` with one `O_APPEND` write per at most 1 MiB, header on a new file, repairing newline after a torn tail, row check `c` = first 16 hex of the sha256 of the canonical bare row, stamp `ino:size:mtimeNs`.
- Pointer: under the facts lease `repository-graph-facts:<workspace>` the writer re-reads the pointer, compares it with the head it built on (compare-and-swap), fences on the ask document and swaps `current.json` by temporary and rename. A tombstone is the same swap with `manifest: null`, `parent`, `reason: reset` (nothing is deleted, as in the original).
- Retention: after a build that is alone, the newest 4 manifests (and the head) keep their documents; anything older than the 10 minute grace is removed.
- Identity: the CLI passes `identity` (registry authority) and `implementation` (workspace implementation digest) from `public_catalogue::producer_identity`, so the Rust readers admit the manifest (`identity` must equal the registry identity; a different `implementation` only marks it stale).
- The leases and the physical image checks come from the cache-store crate: new `write_existing_repository_graph` / `GraphGenerationWriter` (`🔒️custody/generation_writer.rs`) open the store through the same three queued read grants, the settled boot proof and the graph marker check as the readers, then take exclusive `LeaseWriteTransaction` leases in the machine lease namespace (the same primitive the report publisher uses).

## Verification
- Rust fixture tests (`🧪️tests/🦀️.rs`, 11 pass): publication protocol (pointer, digests of every leaf, member rows and their checks, claim documents and leases given back, unchanged second publication writes nothing, delta provenance after an edit), a held claim blocks and cancellation stops the wait, a dead claim is collected, custody reset (purge callback, tombstone, parent, nothing deleted, next generation continues above it), fact index header.
- Oracle `graph-custody-oracle.ts` (TypeScript readers, bun) on a scratch store of the real workspace: pointer, manifest (`readGenerationManifestV1`), all 5329 owner fragments (`readGenerationFragmentV1`), fact index decoded (`unpackFactIndexV1`) and **re-encoded by the TypeScript codec to identical bytes**, member index proof complete (5332 leaves, 0 stale, 0 unindexed, 0 rejected rows).
- Schema validation of the manifest by the generation schema validator (existing test).

## Warm re-seal (release, real workspace, 2 cpus, loaded machine)
Before: walk 2.0 s, seal 0.8 s, total 2.9 s. After: total 0.96 s warm into the custody store (walk 0.29, read 0.18, scan 0.12, assemble 0.22, stamps 0.03, seal 0.05); cold publication 1.8 s. Changes: directory-stamp walk (a directory with a settled, unchanged mtime is answered from `directories.json`), edges grouped by owner once (was quadratic), stamps and directory caches written only when they changed, existing leaves skipped by size, retirement against the manifests instead of a full re-hash.

## Reset (`⌨️command/🦀️.rs`, `graph_reset::try_run`)
Catalogue `reset` keeps `effect` and gains `nativeHandlers: ["graph_reset::try_run"]`. The handler opens the store through the writer crate, purges the generations the TypeScript way (`project_reset` plan), swaps the tombstone under the facts lease and resets the native stamp directory, then sets `SEMIO_GRAPH_RESET_DONE=1` and returns `None` so the retained command still clears the tool-local state; `invalidateBuildGraphV1` skips its own tombstone when the variable is set. Cancel exits 130, io error 1. The old `reset_native` in `native_graph.rs` was removed.

## Real store: status
- Switch not performed. `cargo check -p semio-framework-repo-cli` currently fails only in a concurrent edit of another agent (`🚢️fleet-status/📥️readers/🕰️generation/🦀️.rs` defines `read` twice and `readers/🦀️.rs` expects `read(&Context)`); my `graph_reset` / `native_graph` glue raised no error after fixing its module path (`super::super::graph_reset`), but borrow checking did not run. The `repo` binary therefore could not be built, so `repo show projects`, `repo graph --json` and the oracle against `.cache/b/g/m` are not yet executed. Scratch-store results above are the evidence so far.
- Next: once that file compiles, build `repo` into the scratch target, run `repo graph --graph-policy=fresh`, then `repo show projects`, `repo graph --json` and `bun graph-custody-oracle.ts .cache/b/g/m/generations`; compare with the scratch results before keeping it.

## Limits
- No journal (`j/`) and no frontier: the native build is a single wave.
- Full TS inference (compiler, bun.lock) is not replicated; the TS `fresh` verification semantics are unproven.
- The shared fact-shard cohort lease and the queue fairness ticket are not used (direct exclusive try-acquire, as the report publisher does).
- Tool-local cache clearing remains in the retained TS reset command.
- TS deletion: only `🕰️generations/🗜️packed-documents`; the rest still has importers.
