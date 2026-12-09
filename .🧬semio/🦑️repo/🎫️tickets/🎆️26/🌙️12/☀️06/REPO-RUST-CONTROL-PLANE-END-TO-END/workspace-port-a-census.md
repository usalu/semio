# Port: `generate taxonomy census|duplicates|package-adapter` to native Rust

Crate `semio-framework-repo-semantic-census` (`🔍️discovery/🧩️semantic-census/`, root `🦀️.rs`, `pub fn run(context, args, out, err) -> i32`). Added to the root `Cargo.toml` members.

## Verification
- `cargo test -j2 -p semio-framework-repo-semantic-census`: 5 passed, 1 ignored (repo walk).
- Fixtures `🧫️fixtures/🔣️.json` come from the real TypeScript (oracle `workspace-port-a-census-oracle-synthetic.mjs`, node 24 `--experimental-transform-types`) over five synthetic repositories (empty, cross-component import edge, duplicate cluster, manifested collection with package exports/py/go/rs, rust `#[path]`). All four renders are byte-identical to Rust's written files.
- Whole repository (14484 records): TS (`workspace-port-a-census-oracle-repo.mjs`, ~16 min) vs Rust (ignored test `repository_renders_for_comparison`, set `SEMIO_CENSUS_OUT`):
  - `census.md` identical except the `Problems:` count line; `duplicates.json`/`duplicates.md` byte-identical; records, edges (57547) and duplicates (338) identical.
  - `census.json` differs only by missing problems: 33514 of 34867 present, in the same order (Rust is a strict subsequence of TS).

## Gaps and deviations (honest list)
1. **Package problems (1353 of 34867 problems)**: `packaging-violation` 761, `manifest-without-marker` 275, `package-implementation` 261, `package-role-unresolved` 53, `unknown-role` 2, `unknown-lang` 1. They come from TS `discoverPackageProblems`; fork A's `discover_packages` returns packages only. Seam is ready: `census::build(..., package_problems)` receives them and places them where TS does; `lib.rs` `analyze` currently passes an empty list. Close it by having the discovery crate return `Vec<PackageProblem>` (kind, path, message).
2. `package-adapter`: not ported (`semanticPackageAdapterPreview` and the projection engine are out of reach). Returns en/de "taxonomy package-adapter is not available natively", exit 1. This is the permitted gap.
3. `validateTaxonomy` (20 audit modules) is not run; it yields `[]` for a loadable taxonomy in TS, so no `taxonomy-schema` problems are missing for a valid taxonomy.
4. `--scope` is not supported (the TS verb never passes it for census/duplicates).
5. Approximations: Extended_Pictographic table for ticket mounts; V8 JSON.parse error text for `collection-manifest-invalid`; no NFC normalization.
6. Fork A's `Taxonomy::load` also requires the caching policy file; the tests copy it into the synthetic repos (TS does not need it).
7. No TS deleted: `🟦️.ts` of the census is still imported by `🧪️tests/🔬️workspace-contract/🔭️package-discovery` and `🧬️mutation-taxonomy`, and `taxonomyTicketDirectory` by `taxonomyCliTicket`. `🎛️commands/🏭️generate/🟦️.ts` (untouched, parent-owned) is the remaining importer to drop.
8. Debug-build runtime on the full repository is long (~18 min under load); release build ~2 min.
