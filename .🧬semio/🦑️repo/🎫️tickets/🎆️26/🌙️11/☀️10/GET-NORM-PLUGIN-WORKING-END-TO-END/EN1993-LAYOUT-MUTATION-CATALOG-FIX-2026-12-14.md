# 🧾️ EN 1993 and Layout Mutation Catalogue Fix, 2026-12-14

Follow-up of `EN1991-MUTATION-CATALOG-FIX-2026-12-14.md`. Test: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🦠️mutation-catalogs/🟦️.ts` (law `mutation-without-fixture`). Scratch `🗑️generated/en1993-catalog/` deleted at the end.

## Counts (`mutation-without-fixture`)
| Target | Before | After |
|---|---|---|
| en1993 | 545 | 0 |
| layout | 11 (manifest of 40, 18 of the 58 `KINDS` unlisted) | 11 (manifest of 58) |

Layout stays at 11 because those leaves have no fixture at all (see below); the manifest growth from 40 to 58 did not add breaches since 15 of the 18 added kinds already had committed fixtures, which are now registered.

## en1993 root causes (same defect class as en1991)
1. Catalogue dropped by the live registry: `mutationCatalogProblems` rejected `en1993-1-any` (3 vectors, `change-buckling-length-column-stiffness-a/-b`, `change-material-ductility-ultimate-strain`, registered a shortened `mutationDirectoryName` and fixture directory that does not render the `mutationId`). A rejected catalogue is dropped and every mutation of the capability reads as `mutation-without-fixture`. Fixture directories renamed to the leaf name; catalogue, `mutate-en1993-1` feature rows, Rust `fixture!(...)` table and Python map rewritten (token-boundary match).
2. Manifest drift: two manifests of the same artifact/standard/subset (559 and 694 entries) against 701 `KINDS`; collapsed to one manifest of 701 in `KINDS` order, entries generated from the leaf descriptors. 7 entries were missing. All 694 existing entries differed from the descriptors in exactly one field: `payloadSchema` was `🧬️.schema.json`, the descriptors (source of truth, as in en1991) say `🧬️schema/🔣️.json`; aligned. en1997 still carries the old spelling (not touched, not in the failing set).
3. No duplicate scenarios and no truncated leaf directories (leaf names were intact, only fixture names were shortened); 701 vectors, 701 fixture directories, 701 leaves.

## Layout (phase 1: kinds settled)
- Source of truth: `KINDS` (58) equals the 58 leaf descriptors equals catalogue `kinds` (58). The manifest held 40; the 18 missing kinds were added from the descriptors (outcomes, variant, operation); the 40 existing entries differed only in `payloadSchema` (same old spelling). Manifest now 58.
- 15 of those kinds had a committed mutation-only `🧾️wire-witness` fixture on disk but no catalogue vector: registered as scenario `wire-witness` (existing fixtures, nothing invented). The shared law table (`✏️s/🧪️tests/🧪️mutation-vectors/🦀️.rs`) counts a wire witness as coverage.
- Layout leaf and catalogue now consistent: `mutationCatalogProblems` and `mutationManifestProblems` return nothing.

## Layout leaves without any fixture (11), Rust-produced vectors owed
Capability `layout-1-mutate`, leaves under `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/`: `create-paragraph-style`, `delete-paragraph-style`, `create-parent-page`, `delete-parent-page`, `create-spread`, `delete-spread`, `set-page-spread`, `reorder-layer`, `set-parent-page-content`, `replace-document`, `set-page-background-drawing`.

### Phase 2 status: not produced
- Gate not met: the cargo host never went quiet (a `cargo` process was present in every sample over several minutes; other agents build continuously), so no `repo cargo` run was started.
- Prerequisites besides the gate: layout has no `🧪️tests/🔬️vectors` crate on the shared law table (`semio_s_mutation_vectors::assert_committed_vectors`), and its 32 registered bundles use the older nested layout (`🦠️mutation`, `🎯️outcome`, `📸️snapshot/⬅️before|➡️after`, `🔺️diff`), which the shared table rejects as foreign folders. Producing flat bundles requires that crate (Cargo member plus `#[path]` test, as in block 2d), converting the 32 nested bundles to flat role files, then one `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test ...` with `SEMIO_MUTATION_VECTORS_PRODUCED_DIR` for the producer diffs of the 11 new bundles (after-snapshots from the production applier, never hand-pasted).
- The 15 registered wire witnesses (`update-paragraph-style`, `update-text-frame`, `update-layer`, `create-character-style`, `update-character-style`, `update-parent-page`, `update-spread`, `set-page-parent`, `set-page-guides`, `set-story-runs`, `update-link`, `set-page-overrides`, `create-layer`, `set-frame-layer`, `reorder-frame`) are mutation-only; upgrading them to applied vectors belongs to the same pass.

## Scripts (kept)
- `sync-mutation-catalog.py <subset-root> [--write] [--partial]`: generalization of `sync-en1991-mutation-catalog.py`; derives kinds, leaves, capability and fixture names from the subset root; renames fixtures, rewrites references in the subset `🧪️tests` tree, registers existing wire witnesses, collapses manifests (`--partial` tolerates kinds without a fixture and lists them).
- `mutation-registry-probe.ts <artifact-slug>`: loads the live oracle registry and prints catalogues, manifests and `mutationFixtureBreaches` for the slug.
- `en1991-catalog-probe.ts <subset-root>` (reused unchanged).

## Verification
- `repo test-file` mutation-catalogs: 31 pass, 1 fail (live-registry `mutationFixtureBreaches` equality). en1993: 0 breaches; layout: 11; remaining others outside this task (en1998 374, block 3d 28 and 5d 41, remodel 35, stdio, draw, energy, raster).
- `repo test-file -- ✏️s/🔌️plugins/📕️norm/🧪️tests/🔮️catalogue/🟦️.ts`: 3 pass, 0 fail.
- Note: `repo test-file` reads a frozen source snapshot; an earlier run reported stale counts (482 en1993, 11 layout) because the snapshot predated the edits; a later run showed a fresh snapshot hash.
