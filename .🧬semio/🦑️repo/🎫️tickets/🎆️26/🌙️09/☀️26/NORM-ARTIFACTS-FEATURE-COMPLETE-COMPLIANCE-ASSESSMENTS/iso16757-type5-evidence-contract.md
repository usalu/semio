# ISO 16757-5 Type 5 evidence contract

## Authority and boundaries

[ISO 16757-5:2025](https://www.iso.org/standard/85071.html) identifies the published edition and scope: product geometry, product variants, parametric geometry and generated IFC geometry. The [published EN ISO 16757-5:2025 catalogue text](https://standards.iteh.ai/catalog/standards/cen/2585126f-28a7-4a6e-9e8d-b87db67a0fc9/en-iso-16757-5-2025) identifies Type 5 as minimized 3D geometry and gives a maximum of three geometric elements. The preceding `iso16757-view-representation-2026-12-10.md` records §5.4's product and recognizability requirements. These public excerpts do not establish an application data model, assessor identity format, fingerprint algorithm, inheritance rules, or how nested boolean/reference trees count as geometric elements. Those are design decisions or require examination of the complete authoritative text. A stored assessment is evidence of a human judgment, not independent proof of compliance.

## Proposed minimum persisted contract

Add to each `Product` and `ProductVariant` an optional `type5` object, with exactly:

```text
Type5Evidence {
  geometryId: GeometryId
  recognition: RecognitionAssessment?
}
RecognitionAssessment {
  result: recognized | notRecognized
  assessedClassId: ProductClassId
  assessedGeometryFingerprint: GeometryFingerprint
  assessor: string
  assessedAt: ISO-8601 UTC timestamp
}
```

A missing `type5` means no explicit association; missing `recognition` means unknown. A distinct named association declares the referenced geometry to be Type 5 and avoids treating every `GeometryObject.shape` as Type 5. `Product.type5` and `ProductVariant.type5` are independent: resolve a variant's explicit association first, otherwise use its parent product's association only as a documented application inheritance rule; do not infer a view from series geometry. Report the association's source and resolved geometry ID. Product and variant may refer to different geometries; an explicit variant association with unknown or stale evidence must never fall back to the product assessment. If inheritance is not confirmed by the authority, keep its result application-scoped and do not claim independent variant conformance.

The assessment identifies the assessed class and a deterministic content fingerprint of the complete effective geometry, including transitively referenced nodes and transformations. Fingerprinting must include versioned canonical serialization and reject missing/cyclic references; hash algorithm and version belong in the fingerprint value, for example `sha256:v1:<hex>`. Resolve class and geometry afresh; class mismatch, fingerprint mismatch, unresolved geometry, or missing assessment gives unverified, never recognized. A fresh negative assessment is a negative finding, not unknown. Assessors and timestamps are provenance, not proof of their expertise. Validate IDs, nonempty assessor, timestamps, parent linkage and references on mutation. The representation's element count is separate from recognition; do not enforce a count using the existing primitive-occurrence function until the normative element semantics are established.

## Parallel implementation slices

Paths are relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/`. Agree the contract and event names before parallel edits. Files are shared and must be reread before edits.

1. **Typed catalogue and persistence.** Define `Type5Evidence` and `RecognitionAssessment` with the catalogue snapshot facets under `🧬️schema/📸️snapshot/📚️part-1-catalogue/` (Rust, JSON Schema, GraphQL, protobuf, TypeScript); add explicit SQLite projection and read/write under `🚪️io/🪶️sqlite/📸️snapshot/`, and snapshot/diff text and binary round trips. Own type definitions and storage; provide stable interfaces to the other slices.
2. **Authoring and events.** Add association and assessment set/clear operations in `🧬️schema/🧬️mutations/` and `🧬️schema/🧭️edit-rules/` (actual edit-rules path is `🧬️schema/🧬️mutations/🧭️edit-rules/`); cover sparse diff apply/absorb/inverse in `🧬️schema/🔺️diff/🗂️keyed-row-sections/`, codec declarations in `🚪️io/💾️binary/🧬️mutations/`, and controls/dispatch in `✏️editor/🎮️commands/`. Ensure undo, concurrent unrelated edits, reference validation and clear operations are tested. Avoid modifying slice 1's definitions while schema owner lands them.
3. **Assessment and invalidation.** Resolve product/variant associations, compute versioned geometry fingerprint and compare recognition provenance in the existing ISO-09 report/check implementation; register geometry, nested reference, class, association and assessment dependencies through `✏️editor/🧮️incremental/`. Add language-neutral witness cases and independent third-party comparison for the fingerprint and later, once defined, the geometric-element interpretation. Cover unknown, yes/no, class and geometry staleness, variant overrides, missing references, cycles and reload. This slice reports Type 5 evidence only; IFC export and distinct port placement are separate work.

The prior persistent-authoring audit identifies `GeometryObject` as undiscriminated, product/series/variant references as untyped, and SQLite as explicit projection. Those are app observations, not ISO requirements. No product files were edited and no implementation tests were run for this research.
