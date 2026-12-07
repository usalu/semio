# BIM IFC Interchange Boundary

## Inventory (symbols actually used)

`grep -r semio_s_artifact_stdio_ifc` over the BIM plugin tree finds exactly two Rust files: the codec module `…/🚪️io/📤️export/🏗️ifc/🧱️codec/🦀️.rs` (mounted into `semio-s-artifact-bim-model-schema`) and its unit test file (mounted into the snapshot crate). Symbols: `decode_ifc2x3`, `encode_ifc2x3` (base) and `Ifc2x3Snapshot`, `STDIO_IFC2X3_DOCUMENT_SCHEMA` (base-model). Yet 249 BIM manifests (model facade, schema, editor, House example, every carve/test crate) declared `semio-s-artifact-stdio-ifc-2x3-base` and `-base-model` (vestigial copies of one dependency list). Real byte-level IFC2X3 callers all go through `codec::{encode,decode}_document`: export `encode(Schema::Ifc2x3, …)`, import `import_ifc2x3`, and tests of those two plus io/editor/viewer test crates.

## Design

- Contract (BIM-owned, schema-side): `codec` module now holds the narrow trait `Ifc2x3Documents { encode(Part21Document) -> bytes; decode(bytes) -> Part21Document }`, a once-composed provider slot `compose_ifc2x3`, the unchanged public `encode_document`/`decode_document` (error "no IFC2X3 provider is composed" when none) and the pure Part-21 IFC4 codec (no catalog needed).
- Provider: new crate `semio-s-artifact-bim-model-ifc-2x3-stdio` (`…/🧱️codec/🏭️stdio-2x3/`) implements the trait over the stdio IFC2X3 base codec, exposes `compose()` (idempotent); the only crate (besides the stdio packages) that names the catalog-backed packages. It owns the 2x3 round trip and the 2x3/IFC4 mutual refusal tests; the codec test file keeps IFC4 round trip/refusal plus the no-provider case.
- Composition: production at `subset()` of the v1 subset root (`✳️any/🦀️.rs`, package `semio-s-artifact-bim-model-v1`), i.e. where the io declaration with the IFC serializers is assembled; export `encode` and import `import_ifc2x3` compose under `cfg(any(test, feature = "testkit"))` via optional dep (`testkit` feature) plus dev-dep, so every existing IFC test (IFC4 round trip, IFC2X3 rejection, energy export oracles) keeps running unchanged. Four import tests that called `codec::encode_document` directly now use export `encode(Schema::Ifc2x3, …)`.

## Changed files

- Codec + tests rewritten: `…/🧱️codec/🦀️.rs`, `…/🧱️codec/🧪️tests/🔬️unit/🦀️.rs`
- New: `…/🧱️codec/🏭️stdio-2x3/{🦀️.rs, 🧪️tests/🔬️unit/🦀️.rs, 📦️packages/🦀️rust/Cargo.toml}`
- Composition: `…/✳️any/🦀️.rs`, `…/🚪️io/📤️export/🏗️ifc/🦀️.rs`, `…/🚪️io/📥️import/🏗️ifc/🦀️.rs`; import tests mep, horizontal, ifc, energy, circulation
- Manifests: both stdio IFC2X3 deps removed from 249 BIM manifests (script `bim-ifc-boundary-apply.py` in this ticket); provider added to v1 (normal), export and import (optional under `testkit` + dev-dep); model `Cargo.toml` workspace member; `Cargo.lock` edited by hand for the owning packages (removed edges, new package block, no generate-lockfile); `📋️build-owners.json` entry.

## Closure size (crates reachable in `Cargo.lock`, 1030 -> 1031 packages)

| root | before | after (lock, incl. optional/dev edges) | after, non-test build (provider not composed) |
|---|---|---|---|
| model-schema | 675 | 634 | 634 |
| House example | 673 | 636 | 636 |
| viewer | 1000 | 1001 | 963 |
| editor app (bim) | 1018 | 1019 | 981 |
| export ifc / import ifc-2 | 809 / 810 | 810 / 811 | 772 / 773 |
| io | 1002 | 1003 | 965 |
| facade (composes via v1) | 1029 | 1030 | unchanged by design |

The catalog and base codec (about 37 packages incl. the huge entity/type shards) are now reachable only from the provider; pure model/example crates drop it even in the lock. Cargo.lock also records optional/dev edges, so export/import/viewer/editor/io still show it there; their non-test builds do not compile it.

## Verification

Read-through only. `repo limits` on the 5 touched manifests reports no BIM-related finding (remaining over-limit lines are existing stdio/pdf and drawing lock findings). No cargo check: `repo capacity status` showed -456 MB spare (below the 3000 MB threshold) with critical builds running; run `repo cargo --parallelism=1 -- check -p semio-s-artifact-bim-model-schema` and a test of `semio-s-artifact-bim-model-ifc-2x3-stdio` when capacity allows. Follow-ups: the vestigial copied dependency lists in carve crates hide further unused deps; a hub/headless host that executes IFC2X3 without `subset()` must call `semio_s_artifact_bim_model_ifc_2x3_stdio::compose()`.
