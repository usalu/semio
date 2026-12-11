# IFC catalog pack prototype and fidelity audit

Held source: `/Users/ueli/.lv/o/3f08/c/62431105116a`. Production files were not edited. The common declarations crate already exports `embedded_catalog` and its IFCP decoder in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📚️catalog/📦️pack/🦀️.rs`; none of the three held catalog assemblers calls it. IFC4x3’s IFCJ resource is separate validation metadata, not an IFCP catalog assembler.

## Proof and limitations

`ifc-pack-oracle.py` independently decodes raw DEFLATE with Python zlib and parses all IFCP tables, compares the full result with retained metadata except the separate validation field, and checks real shard 00 entries. Successful runs: IFC2x3 `20261210T005132979Z-11230-uo35at`; IFC4 `20261210T005450411Z-22423-xtqhhv`; IFC4x3 `20261210T005450400Z-22422-oorzrt`. `ifc-pack-prototype.ts` additionally checks source digest, EXPRESS extraction, third-party Node zlib, exact re-encoding and rendered constructor files. IFC2x3 successful run `20261210T005655712Z-29222-71ubo2` compares all 10 real components and the assembler byte-for-byte, and checks declaration names and 1,402 attribute names against the existing independent IfcOpenShell fixture. This establishes source-level comparison, not execution of the Rust decoder or compilation.

| Dialect | Entities | Types | IFCP bytes | Inflated bytes | Constructor bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| IFC2x3 | 653 | 327 | 71,461 | 221,209 | 1,894,062 |
| IFC4 | 776 | 397 | 85,369 | 308,028 | 2,419,495 |
| IFC4x3 ADD2 | 876 | 436 | 96,806 | 347,676 | 2,733,145 |

## IFC2x3 candidate

`ifc2x3-ifcpack-candidate.patch` is a ticket-local candidate, SHA-256 `43f9a9767dec7c8623dec4803ace9e322d2efb99848e40f6afeb6475e0eeefa9`. It replaces the existing `build_catalog() -> IfcCatalog` implementation with `embedded_catalog(include_bytes!("catalog.ifcpack"))`, removes ten shard dependencies from the catalog manifest and removes those dependencies from the catalog package entry in the IFC workspace lock. It preserves the pre-existing declarations dependency and owner-side initialization. `ifc2x3-candidate-check.py` applies all patch hunks in memory against held inputs and independently parses both TOML files: successful run `20261210T010427332Z-51238-hyvjcz`. It finds ten shard package records still present: the workspace still explicitly contains those crates. The held Rust, TypeScript, TOML and JSON consumer search found no direct shard consumer other than the parent assembler and manifests; this does not remove independent workspace selections.

The patch is not a complete migration: `📚️catalog/🛠️extract/📁️generate.ts` still emits the old assembler and shard crates, the catalog test asserts the old rendered assembler, and workspace members and lockfile need a deliberate complete update if the shards are retired. Adapt generator and independent fixtures first, preserve other dialect behavior, and verify actual Rust decoding, native and Wasm build/test and locked dependency resolution before applying. No Cargo build, native/Wasm benchmark, first-use memory/latency measurement or daemon restart was run; reduced compilation memory remains unmeasured.

## Dialect constraints

IFC4 retained native Rust differs from metadata/IFCP in four publicly exposed raw strings: one derived expression and three function bodies. Their exact before/after strings are recorded in `ifc4-raw-text-differences.md`; `ifc4-difference-audit.ts` produces the audit. A whitespace/comment heuristic is not an EXPRESS lexer and does not prove token or literal equivalence. `IfcCatalog.functions` and `IfcDerivedDeclaration.expression` expose the strings publicly, so even token equivalence would not prove identical API output. Keep IFC4 unchanged pending a single authority decision and raw-string fixtures.

IFC4x3 component constructor text matches the metadata renderer, but its assembler exposes `catalog()` and `cached_catalog()` with a `OnceLock`, unlike the generic renderer. Cold-cache behavior and both public APIs require explicit verification. `source.json` explicitly sets `validation.structural: true`; the generator applies this authored validation override after extraction, whereas extraction alone defaults it to false. The IFCP catalog does not carry the separate validation object, so preservation must be demonstrated at the actual validation consumer and cannot be inferred from IFCP equivalence. Keep IFC4x3 unchanged until those checks and fixtures exist.
