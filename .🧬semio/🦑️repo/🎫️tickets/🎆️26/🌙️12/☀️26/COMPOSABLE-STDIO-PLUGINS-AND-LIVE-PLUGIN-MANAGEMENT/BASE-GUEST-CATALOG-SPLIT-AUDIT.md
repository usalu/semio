# Base guest catalog split audit

The base guest still depends on semio-hub-stdio-catalog through the semio-hub-stdio production dependency. Its generated selected_contributions directly calls every selected artifact crate, so the existing family runtime ownership does not remove those crate dependencies from this guest.

## Assembly effects

AssemblyPlan::new constructs every selected ArtifactAssembly, validates the local native factory/receipt bijection, and derives artifact kinds from those factories. apply adds every definition-only assembly with artifact_definition, adds every runtime declaration with artifact, and adds all derived kinds. The generated selection currently directly includes runtime contributions for **binary, Markdown, EPW and IDF**, not Markdown alone; all other selected contributions are definition-only. Reducing the plan to Markdown alone would therefore discard binary runtime and the other selected definitions in the descriptor, in addition to the factory/receipt and kind effects.

## Existing schema projection

The raw-deflate generated catalog bundle currently contains 38 ordered artifact schemas and 12 provider projections. The projection crate parses and validates its v2 bundle, reconstructs schema definitions, verifies receipt/provider closure, and builds the full stdio.artifact-catalog.v1 semantic topic. The catalog definition crate already exposes this without linking artifact implementations. The catalog's definition_roster_commits_to_the_byte_identical_catalog_payload test compares that topic with the full native registry and with serde_json; native admission independently recomputes and compares the full catalog. This test proves topic parity, not parity of builder artifact definitions, runtime declarations, kinds, ordering, or complete guest descriptor.

## Safe boundary for a follow-up

A sound split must retain binary, Markdown, EPW and IDF runtime contributions and their validated factories; construct the other definition-only builder inputs in the original selected order from the schema bundle; keep the exact full catalog topic from the schema projection; and move the catalog schema export and package identity dependency to a lightweight owner. It must compare the complete assembled descriptor and registrations against the current full-plan result, as well as retain the existing full-native-vs-bundle trust admission test and a dependency graph assertion. The bundle API currently returns only a topic, not the ordered builder definitions, and the topic sorts definitions and reduces descriptor bytes to hashes. Consequently that topic alone cannot reproduce or verify the builder inputs. The existing component-assembly test also expects the full 36-definition lookup behavior and would need to be rewritten around the new contract (the current bundle contains 38 definitions).

## Implementation and verification

The schema projection now returns the full ordered authored definitions alongside the verified catalog topic. Each definition reconstructs schema-named executable identities; no executable factory or descriptor bytes are fabricated. The base guest validates its four local runtime assemblies and factory receipts, compares each local definition to its prepared counterpart, and inserts the remaining prepared definitions in order. The source producer derives the local roster from the composition authority. Native full-registry admission and receipt authoring remain unchanged.

A native parity test compares every ordered prepared definition with the full authoring assemblies and the existing third-party JSON topic oracle. A base guest test compares the complete encoded descriptor against the original full-plan builder. Prepared roster tests cover missing and repeated local definitions. These Rust tests have not been run while the existing Cargo work is active.

Direct producer tests passed all eight bodies through the ticket harness, including schema-validated fixture regeneration, byte-equal checked-in base source, exact production dependencies, every family native factory selector, and both independent TOML parsers. The binary family source was stale and was regenerated through its selected-owner producer; it now filters its deflate and zip factories by the authored IDs.
