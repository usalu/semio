# 🧾️ EN 1991 Mutation Catalogue Fix, 2026-12-14

Test: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🧪️tests/🦠️mutation-catalogs/🟦️.ts` (law `mutation-without-fixture`, rule `mutationFixtureBreaches`). Scratch `🗑️generated/en1991-catalog/` deleted at the end.

## Counts
| Target | Before | After |
|---|---|---|
| en1991 | 713 | 0 |
| generation2d | 14 | 0 |
| process3d | 16 | 0 |
| layout | 11 | 11 (needs Rust vectors) |

The whole test file: 31 pass, 1 fail before and after; the one failure is the live-registry `mutationFixtureBreaches(...)` equality, now listing only layout (11) and en1993 (545, another agent's in-progress manifest, not present before; same shape, see below). `repo test-file -- ✏️s/🔌️plugins/📕️norm/🧪️tests/🔮️catalogue/🟦️.ts`: pass, 0 fail.

## Root causes
1. A catalogue that fails `mutationCatalogProblems` is dropped by the live registry, so every mutation of its capability is reported `mutation-without-fixture`. The vector rows themselves were all present (324 of 324 `KINDS` for en1991, 324 fixture directories on disk, one `✅apply` bundle each).
   - en1991: three vectors (`change-rail-load-group-assumed-longitudinal`, `change-rail-load-group-factor-longitudinal`, `change-dust-explosion-static-opening-pressure`) registered a shortened `mutationDirectoryName` (and fixture directory) that does not render the `mutationId`. Fixture directories renamed to the leaf name (`sourceMutationDirectoryName`, which equals the leaf descriptor directory), catalogue and `mutate-en1991-1` feature rows updated. Longest path 174 chars.
   - generation2d: five leaf and fixture directories were truncated to the verb (`🔢️change`, `✂️disconnect`, `📍️move`, `🏷️rename`, `🔄️replace`); renamed to emoji + mutationId like generation3d.
   - process3d: `🔁replace-machine` renamed to `🔁replace-machine-capabilities`.
   - All references rewritten by token-boundary match inside the artifact tree (Rust `#[path]`/`include_str!`, `Cargo.toml` path, TS imports, feature tables, Python map, descriptor `owner`, oracle catalogue) and line-scoped by artifact slug in `📚️library/🔣️schema-catalog.json`, `📓️schema-catalog.md` and the schema-document-index entries of the two plugins. Longest resulting path 247 chars (limit 256).
2. en1991 manifest drift: `🔮️oracles/🔣️.json` held three manifests of the same artifact/standard/subset with 247, 252 and 319 entries (prefixes of `KINDS`, concatenation artifact; en1997 had the same). Collapsed to one manifest of 324 entries in `KINDS` order; entries generated from the leaf descriptors (`outcomeClasses`, `aggregateVariant`, `semanticKind`, `payloadSchema`); all 319 existing entries were byte-equal to the recipe (zero drift), 5 were missing and were added.
3. No duplicate scenario directories and no missing en1991 fixtures were found.

## Scripts (kept)
- `sync-en1991-mutation-catalog.py [--write]`: KINDS + descriptors to manifest, catalogue directory names, fixture renames, feature rows.
- `rename-truncated-mutation-directories.py <subset-root>... [--write]`: derives the rename map from catalogue vectors, renames leaf and fixture directories, rewrites references.
- `en1991-catalog-probe.ts <subset-root>`: prints `mutationCatalogProblems`/`mutationManifestProblems` (run with `repo tools exec bun -- <script> <abs subset root>`).

## Leaves needing Rust-produced vectors (layout, 11)
No fixture directory, no catalogue vector and no `testEvidence` exists for these manifest mutations (capability `layout-structure-mutate`, leaves under `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/`): `📝️create-paragraph-style`, `🗑️delete-paragraph-style`, `📖️create-parent-page`, `🗑️delete-parent-page`, `📓️create-spread`, `🗑️delete-spread`, `📓️set-page-spread`, `🪜️reorder-layer`, `📖️set-parent-page-content`, `📄️replace-document`, `🖊️set-page-background-drawing`. Each needs a flat bundle (`🔣️.before/after/mutation/outcome/diff.json`) under `🧪️tests/🧫️fixtures/🧬️mutations/<leaf>/✅apply` with the Rust producer diff, registered as a vector of catalogue `layout-1-any` (whose `kinds` also lists 18 kinds absent from the manifest: separate drift to settle by the layout owner).

## Observation outside scope
en1993 `🔮️oracles/🔣️.json` (modified concurrently by another agent) currently yields 545 `mutation-without-fixture` breaches; likely the same class (catalogue or manifest drift), not touched.
