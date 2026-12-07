# Schema Document Index Sharding

## Problem

`✨️derive/🗂️schema-document-index.json` (2.2 MB, 139 search roots, 7533 documents) was a compile input of every crate using the derive macros. Any schema add or remove anywhere rewrote it and restarted every deriving Rust build.

## Design

One shard per search root (plugin, module, or the module owning a `🧬️schema/🧬️mutations` root) in the tracked directory `✨️derive/🗂️schema-document-index/`, mirrored by root: `<root>.json`.

- Shard schema `semio.dsl.mutation-schema-document-index-shard/v1` (`MutationSchemaDocumentIndexShardV1` in `✨️derive/🧬️schema/🔣️.json`): `{ schema, root, documents: { $id: workspace-relative path } }`. Every path starts with `<root>/`; keys are UTF-8 sorted; duplicates resolve to the first path in UTF-8 walk order (unchanged law).
- Law: the bytes of a shard are a pure function of the documents under its own root. An edit changes exactly the shards of the roots whose tree contains it (a nested module root and its enclosing plugin root both, unrelated roots never). Specimen collections, ignored directories and non-`$id` edits change nothing.
- Why one central directory and not shards next to schemas: the taxonomy generator contract lists tracked output roots by path; 139 scattered shards would need a taxonomy edit per new plugin. One directory is one output root, stale removal is a directory diff, and an owner root under a `🧬️schema` directory never gets a non-schema json inside its schema tree. Longest shard path is 136 chars (limit 256).
- Derive (`mutation_schema_document_index`, `🪪️mutation-leaf-attrs-and-schema-index/🦀️.rs`): resolves the search root as before, reads only `MUTATION_SCHEMA_INDEX_DIRECTORY/<root>.json` through `compiler_resources::read` (so rustc tracks exactly that file), validates schema, declared root and path prefix, caches per (workspace, root). A missing shard is a refusal naming the generator command. Referenced documents remain declared as build inputs via the existing `include_str!` list, unchanged.
- Generator (`GenerateSchemaIndexScript`): writes only shards whose bytes change, removes shards no root owns and prunes emptied directories. Preview emits every shard node plus `staleRemovals`. Check (`CheckSchemaIndexScript`) names exactly the missing, outdated or ownerless shard paths.
- Monolithic file removed; the 139 shards were verified equal to the old `roots` object before removal. No compat layer.

## Changed files

All under `🧰️framework/🛍️products/`:

- `💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-index/🟦️.ts` (shard projection, plan, stale listing)
- `…/✨️derive/🧪️tests/🔬️rust-package-commands/🟦️.ts` (apply, stale check, generate and preview scripts)
- `…/✨️derive/📦️packages/🦀️rust/📜️script.ts` (check script)
- `…/✨️derive/🧬️schema/🔣️.json` (shard schema replaces `MutationSchemaDocumentIndexV1`)
- `…/✨️derive/🔖️mutation-source-authority/🦀️.rs`, `🦀️.rs`, `🪪️mutation-leaf-attrs-and-schema-index/🦀️.rs` (directory constant, shard reader)
- `…/✨️derive/🧪️tests/🦀️.rs` (Rust law: reads one shard, refuses wrong root, escaping path, absent shard)
- `…/✨️derive/🧪️tests/🗂️schema-index-stability/🟦️.ts` (rewritten for shards, committed shard stability)
- new: `…/✨️derive/🧪️tests/🗂️schema-index-shards/🟦️.ts`, `🐍️.py` (independent Python oracle), `🧫️fixtures/🗂️schema-index-shards/🔣️.json`
- generated: `…/✨️derive/🗂️schema-document-index/**` (139 shards); removed `…/✨️derive/🗂️schema-document-index.json`
- `🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json`, `🧪️tests/🧫️fixtures/🌳️transaction-taxonomy-snapshot/🔣️.json` (output root is the directory), `🔣️schema-catalog.json` (export name and hash), `📓️schema-catalog.md`, `🧪️tests/🗂️collection-catalog/🟦️.ts` (reads shards)

## Tests

- `repo tools exec --light bun -- test` of `🗂️schema-index-shards`, `🗂️schema-index-stability`, `🗂️schema-document-index`: 18 pass, 0 fail (includes 7 edit-locality cases checked three ways: hand-derived fixture, Python oracle diff, TS diff).
- Real repo freshness (`staleSchemaIndexShardsV1`): `[]`.
- Rust check not run: `repo capacity status` showed 776 MB spare (< 3000 MB) with a critical native build running. The Rust change was reviewed by hand; run `repo cargo` check of `semio-os-kernel-dsl-derive` when capacity allows.
- `repo run @semio-tech/dsl-derive-rs:generate-schema-index` queued behind the graph and did not start in 2 min, so shards were generated through the same `applySchemaIndexShardsV1` entry with a light bun script (`generate-schema-index-shards.ts`, `check-schema-index-shards.ts` in the ticket).

## Notes

- A slip: one `git rm --cached` on the old index file was run and immediately undone with `git reset -q -- <file>` (index only, worktree untouched).
- Residual: adding or removing a document under root R rewrites only R's shard; a deriving crate of R still rebuilds then (exact per-root granularity, not per-id).
