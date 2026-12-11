# EN 1993 GraphQL replica recovery

The 03:44 coordinator wave removed the authored `cases` field and the three case model declarations from the root GraphQL facet, and the case delta declarations from the diff facet while retaining its `CaseRowDelta!` field. Restored only those deleted hunks from retained g1-server blobs: root SHA-256 `39c24247ac899c642744848ee394ecab9d5677ba0d5de0504acdb8020ea144b5`, diff SHA-256 `d7d09191882e3f2ee3efbaf8fb4b5ab3f2f7ae07e4e1e363442cfc6031a4d6fb`. Current diff JSON Schema independently declares the cases delta.

The independent `graphql` library parsed the root and diff facets together, deduplicating their shared declarations as required for composition, and validated every reference. It confirmed `En1993Artifact.cases`, `En1993Diff.cases` and all six case/delta types. No Cargo build ran and TS/proto files were not edited.
