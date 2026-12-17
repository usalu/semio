# Move Member Wire Dry Run

The dry-run script stages eight in-memory projections: root and mutation JSON schemas, both GraphQL and Protobuf schemas, and the snapshot TypeScript decoder. No production files were changed.

The established measure union uses `measure: moveMember`, with an exact three-component signed world offset and no pose. Protobuf reserves measure tag 19 and uses repeated double offset at field 1. GraphQL uses a non-null Binary64Word list; exact cardinality and finite nonzero displacement are enforced by domain decoding because GraphQL lists cannot encode fixed length. JSON schemas require three numeric entries and reject an all-zero triple; AJV was run with strictNumbers enabled.

Bun dry run passed valid negative and positive components, rejected zero, bad length and nonfinite values, checked extra JSON fields, parsed both GraphQL and Protobuf projections, round-tripped binary Protobuf, and executed the prospective public TS decoder against binary64 values. The test transpiles TypeScript but does not typecheck the whole project. The decoder dispatches this operation before existing unconditional pose parsing. Script is dry-run only and must be adapted and re-anchored against fresh live source before applying.
