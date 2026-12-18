# Canonical owner patch chunk (do not apply until all chunks and authored assets are ready)

## `🌐️any/🧬️schema/🏗️structure/🦀️.rs`

```diff
 pub struct FemSolid {
     pub id: String,
     pub name: String,
     pub outline: Vec<[f64; 2]>,
     pub holes: Vec<Vec<[f64; 2]>>,
+    pub footprint_vertex_ids: Vec<Vec<String>>,
     pub base_z: f64,
```

## GraphQL `🌐️any/🧬️schema/🔗️.graphql` and `📸️snapshot/🔗️.graphql`

Add required `footprintVertexIds: [[String!]!]!` to `FemSolid`. Keep all existing fields and their nullability.

## Protobuf `🌐️any/🧬️schema/🛰️.proto` and `📸️snapshot/🛰️.proto`

Add `repeated FemVertexIdentityRing footprint_vertex_ids = 11;` to `FemSolid` and `message FemVertexIdentityRing { repeated string ids = 1; }`. Existing field numbers remain untouched. Consumers validate exact number and lengths against rings after decode, and must not infer missing IDs.

## Snapshot TypeScript `📸️snapshot/🟦️.ts`

```diff
 export interface FemSolid {
   id: string;
   name: string;
   outline: [Binary64, Binary64][];
   holes: [Binary64, Binary64][][];
+  footprintVertexIds: string[][];
```

Add `footprintVertexIds` to `parseSchemaRecord` permitted keys, parse each nested entry with the existing string guard, then perform one explicit per-solid syntax/shape/duplicate validation. The parser must reject malformed, absent or duplicate identities and coordinate/identity ring mismatch; it must not default an omitted field. Do not retain the current early-return object shape before validating the complete set.

## JSON schema

In the root and snapshot `FemSolid` definitions add `footprintVertexIds` to `required`, with nested arrays of strings matching `^v-[0-9a-f]{16}$` and an outer minimum of one. Add localized identity labels and cross-field invariant metadata for exact ring widths and uniqueness across all rings. Apply the same authoritative definition to all embedded `FemSolid` definitions in mutation and diff schema files in the same wave.
