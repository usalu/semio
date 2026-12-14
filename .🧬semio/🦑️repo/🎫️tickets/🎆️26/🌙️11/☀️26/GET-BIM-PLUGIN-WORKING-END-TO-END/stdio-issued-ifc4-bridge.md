# Stdio Issued IFC4 Bridge Prerequisite

Canonical-1034 contains a production output path in the private source: ModelExportWork::step_segmented_ifc receives its authentic IfcExportDocument and SnapshotRead, then OriginalIfcPages::receive_ifc4_graph moves the frozen graph into source-bound Ifc4StreamCheck. ArtifactCommandWork::receive_original_output_chunks transfers the scheduler-provided ArtifactOutputChunks; advance writes bounded pages and take_download yields the editor download. The graph is moved, so this is one consumer, not a simultaneous graph fan-out.

Registered s.stdio.ifc standard 4 instead owns its own IfcSnapshot, with IfcHeader and Vec<IfcEntity>. Its from_part21_document eagerly clones and maps the entire graph and is not a bounded paid receiving operation. IFC4 composer reads IFC4 or text, not BIM. IFC4X3 BimIntoIfc invokes a distinct spatial-only mapping and cannot stand in for IFC4. The paid queued download therefore does not itself constitute registered Stdio artifact publication. A real bridge still needs incremental nested-value conversion, source-bound graph and destination ownership, original scheduler admission and retirement, and a complete source-driven IFC graph.

A small source prerequisite is staged privately as hosted-stdio-issued-ifc4-row-lending-delta, manifest SHA-256 82e995a96dc77af6c01baa34510662b18e62ad3fcbc8b2144b6b7d3e70de2a17, against canonical IFC root 51bb4eb1f3232689a6ea0f69083f00e4dadbf8089b918c50dd12097ca47fa451 with live preimage df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e. The new ifc4_row_for_issued_source checks cancellation, original parent, revision and lease, schema, one unit of work, and ordinal bounds before lending a single existing row. Its borrowed row may contain arbitrarily nested data: a converter must pay every traversal and allocation separately. This does not materialize or publish a snapshot, transfer a graph, or claim a registered Stdio route.

The successor chain verifier rehashed canonical-1034 plus this delta and parsed the changed source with rustfmt. The existing four source preimage drifts remain. No compiler, existing fixture execution, or end-to-end runtime evidence was produced. Builder stage-ifc4-issued-row-lending.mjs performs exact preimage checks.


## Issued-row contract fixture

The successor hosted-stdio-issued-ifc4-row-contract-fixture-delta, manifest SHA-256 80a4b3b76caf41c4685a61bdfc331a365934bd22f6f731351d84a249ad61ea64, adds a consumer inside the existing issued-document fixture. It reads all IFC4 rows by ordinal and compares their IDs/order to the same finished graph, checks end and out-of-range behavior, rejects another lease and revision, and rejects IFC2X3 input. It exercises no snapshot publication or nested conversion. Both successor deltas passed chain rehash and rustfmt parsing (153 deltas, the same four live drifts). The Rust fixture has not been compiled or executed. The builder is stage-ifc4-issued-row-fixture.mjs.


## Funded fixed-leaf receiver

Private delta stdio-ifc4-funded-part21-leaf-delta manifest 230d13e6fee0af30a1bcd2d2accd52750aeb91a4584e8c120ff2e0fff6206f96 and object b601d6430a1e487c3e85d6c4987f82680225b0b6c916df1cae249cbcb547fde8 target the actual IFC4 model snapshot source at live preimage ef255bc75f978a79e50d182e7ec610ab724582233e191a343816aec4def00a96. The real IfcValue receiver admits unset, derived, integer, reference and empty aggregate under one retained item, checks cancellation and occupied output, and refuses all variable-sized types. The included contract fixture checks one-item grant denial, typed values and unsupported text. The caller must authenticate and lend the source in the same turn; this stateless helper cannot itself prove the source. It is not connected to the BIM row lender and does not assemble a row or snapshot. The standalone source parsed with rustfmt. No compiler or fixture was run; canonical verifier requires extending its permitted supplementary preimages for the Stdio model. Builder: stage-ifc4-funded-leaf.mjs.


## Authenticated IFC4 text source

Private successor hosted-stdio-ifc4-text-source-delta, manifest f487f0b1f8faa6f73290a14860d92103a7a6249a4c9c527cab6f9d43358272fd, adds a fixed-frame source cursor tied to graph identity, issued read, revision, operation, generation and parent. It supports entity names and top-level string, enumeration and binary arguments; prepare/commit advances one byte, close is funded, and text_for_issued_source lends the checked str for a bounded receiver turn. Fixture successor hosted-stdio-ifc4-text-source-fixture-delta, manifest 4c1db3b7e50d86c667b8766a5e1107106c66717c57b317fd22487866cda4ac54, checks an actual issued entity name, replay, commit, foreign lease rejection and close. All four row/text successors passed canonical chain rehash and rustfmt parsing; no Rust compilation or fixture execution occurred.

This is the source half, not yet the owned text receiver. Existing RetainedUtf8Buffer in the framework UTF8 module supplies paid reserve, UTF8-aligned bounded append, transfer and retirement; the intended receiver must carry and validate the source scope, debit each buffer operation, retain partial output opaquely and distinguish complete text from incomplete artifact publication. Nested typed values remain unsupported.


## Owned UTF8 receiver

Private Stdio model successor stdio-ifc4-owned-utf8-receiver-delta manifest 343e6ca1bbdfa8025172dd39477874c7c1454e5845acc5c3620e6c95878aae9d follows fixed-leaf manifest 230d13e6fee0af30a1bcd2d2accd52750aeb91a4584e8c120ff2e0fff6206f96. It stages Ifc4OwnedTextReceiver with RetainedUtf8Buffer. The fixed receiver captures operation, generation, parent and original text pointer/length, reserves paid backing, copies at most 60 UTF8-aligned bytes per 64-work turn, transfers only completed text, and retires partial backing and frame. The parent must reacquire the authenticated text using IssuedIfc4Text::text_for_issued_source each turn; pointer identity alone does not authenticate a BIM source. It still returns String and does not assemble or publish IfcValue or IfcSnapshot.

Fixture successor stdio-ifc4-owned-utf8-contract-fixture-delta manifest 0387ce9762c1689adb2ab283fcf94869c23ddc7a13e811088a453b5c11d2922b covers denied item, multi-turn Unicode, foreign text and partial-output retirement. Its source passed rustfmt syntax parsing; it has not been compiled, run, or linked to the BIM source cursor. The independent Stdio source preimage remains outside the BIM canonical verifier whitelist. Builders: stage-ifc4-owned-utf8.mjs and stage-ifc4-owned-utf8-fixture.mjs.


## Cross-crate issued text linker

The successor chain starts with house-issued-ifc-graph-identity-delta manifest 4d890dbd850d0d11a838280895e665b41d060691f6cc2eb58c753bf22a40ac17, exposing the existing monotonic graph identity only after issued-source validation. hosted-stdio-ifc4-funded-identity-text-link-delta manifest bdf423fde96e15998132ddeb29bf32f24d6ef23996ad06f37d79ad4a0b0a307b adds IssuedIfc4TextLink to the BIM editor and its direct IFC4 model path dependency. It checks graph identity, lease, revision, operation, generation and parent, reacquires the source loan each turn, drives the paid UTF8 receiver, pre-funds the output variant in a separate turn and returns complete names or typed string, enum or binary values. Retirement closes receiver, source and link frame. It is an incremental API, not registered artifact publication.

The fixture successor hosted-stdio-ifc4-identity-text-link-fixture-delta manifest 93bbe8c793c9de05321eb8eb2158f9f214dd9e1c221598e9a04fa90e0ff6299d tests issued graph name conversion under one-item turns, same-lease foreign graph and foreign lease rejection, and funded output/link retirement. The graph identity, linker and fixture sources parsed with rustfmt. The Cargo target path exists. IFC4 model and geometry manifests show no direct dependency on BIM editor or BIM IFC, but transitive cycle freedom was not established. The editor Cargo path preimage must be admitted by the source verifier and its lockfile resolved before a build. No compiler, fixture execution, or runtime acceptance was attempted. The earlier address-based proposal remains private evidence and is superseded.


## Native-only linker on canonical 1101

Graph identity successor house-issued-ifc-graph-identity-1101-delta manifest a1e1af598d0819d510e613c925a1eba48317e4d59d8f300bc4a14618ab8d46e7 precedes hosted-stdio-ifc4-native-text-link-1101-delta manifest 15032935dfdd7a8e38b044eb5d11072117e1ff2996d20f2b5cecd1cb6ea29c90 and hosted-stdio-ifc4-native-text-link-fixture-1101-delta manifest 77ae31324ebf15bfe19f540ee9b022e6ecccbf86daf6514b3353bb02df98ba53. The linker imports, types, implementation and fixture block use cfg(not(target_arch = wasm32)); the added IFC4 model dependency is in the matching target-specific Cargo table. Rustfmt parsed the three Rust objects and Bun parsed the target table. This removes this new wasm dependency edge; it does not prove that the entire hosted graph lacks the IFC4 model through other edges. No target-resolved Cargo or WASM build was run.

No nonempty aggregate receiver is staged: such assembly still requires bounded vector backing, paid child transfers and partial retirement. The fixed leaf already covers an empty aggregate.


## Nested value path and aggregate

Private delta house-issued-ifc4-nested-value-path-delta manifest 1711d2898391485c6948ad00f30a5fc7b590875afcba2b03a0596980309e612b adds a sixteen-level numeric breadcrumb tied to graph identity, issued lease, revision, operation, generation and parent. Loans pay for at most seventeen traversed nodes; descend and ascend use one retained item; closure pays for the fixed frame. It was staged against the 1105 IFC root and may need a hunk rebase as other root changes land.

Private aggregate receiver manifest 11a12f96e62315291c6ca702bcdf5588dbf39f9a9125b730637032c6af218bb7 and revised partial-retirement fixture manifest 1a099418c38f276624e4daf932fcc93caac55b7f82c2f4068f4b82ef2f40581b provide bounded 1–1024-child backing, one-child paid moves, complete-only aggregate transfer, and controlled partial vector retirement. The owner checks operation and parent; its caller remains responsible for authenticating each supplied child.

Graph-to-aggregate fixture house-issued-ifc4-nested-aggregate-fixture-delta manifest 1d560c1da617f3c73684f78964aad985820d873e52dec39974e734a7255a6b7f selects a nonempty actual IFC list of fixed scalar/reference children, loans each through the bound path, converts to typed IFC4 leaves and assembles them under one-item turns. It checks foreign-read refusal and funded output/path/owner retirement. The three Rust files parsed with rustfmt. The fixture has not been compiled or run, and its assumption that the default graph contains a qualifying list is not yet independently verified. No complete IFC snapshot or artifact publication is claimed.


## Typed wrappers

Private Stdio successors stdio-ifc4-typed-wrapper-receiver-delta manifest 01fd8fa513b5a3ce24ebdd0c80bba9d3ce64f45d2aeed5df2e040bfb34f0b51b and stdio-ifc4-typed-wrapper-fixture-delta manifest fec38edb8b25fdd9f26346ed3c4b12dc68b5ca3ab6546ec4d029356de469ea30 add a controlled payload for a paid owned type name and complete aggregate children, complete-only typed value transfer, and partial retirement. The fixture checks one-item name denial, typed output and partial retirement. Source caller authentication remains external to this receiving primitive.

house-issued-ifc4-typed-name-loan-delta manifest eb19ac020cc0551bcfc6ea442c3a0fd9c94b4f048a00db162f59bb2ab5de8a62 adds typed_name to the existing IssuedIfc4ValuePath, inheriting its issued graph, lease, revision, operation and parent checks and bounded path work. This loans the exact Part21 type name for the existing paid UTF8 receiver. The source loan and destination wrapper are not yet driven by a shared cross-crate owner, and no native actual-graph typed wrapper fixture is staged; matching child-set proof remains outstanding. Both changed Rust objects parsed with rustfmt. No compiler, test execution or publication was attempted.


## Native typed-value link

Private hosted-stdio-ifc4-typed-link-delta manifest 983996c8b06015fded74571b1e9ac8b4808a28148588d2c70bd491db5ef87a61 contains IssuedIfc4TypedLink, an incremental native owner joining the scoped typed-name loan, funded UTF8 receiver, source child breadcrumb, fixed-leaf conversion, bounded aggregate receiver and typed-wrapper receiver. It returns only a complete typed value and closes its partial payload and each child owner before its frame. It accepts root-level typed wrappers with 1–1024 supported fixed-leaf children; other forms fail closed. It depends on the typed receiver/fixture, typed-name loan, and stdio-ifc4-utf8-path-and-driver-budget-delta manifest bc86121314e0484cc30f53011b60a8524757b037dbf9a53eab77c514ed7392b3. The latter allows 46 work for at most 42 copied bytes so a 17-work maximum path loan and one driver work unit still fit in 64.

The editor Rust source parsed with rustfmt. The historical House IFC contains IFCINTEGER(3) as a real supported typed example, but no finished issued House graph fixture has been linked to this owner. No native fixture was staged, no compiler or runtime verification was run, and no registered artifact publication is claimed.


## Issued demo graph typed fixture

Private house-issued-ifc4-typed-link-graph-fixture-delta manifest 27c1d89fe21267e62d9a5b3cbf55f9330ad153acfab58a373a34f78c723667f2 adds a native test based on the committed Demo House authored model and a real issued IFC4 graph. It selects a material IFCMASSDENSITYMEASURE typed real, feeds the scoped typed link under one-item, 64-work turns, checks its typed name/value, rejects another lease and retires the output, link and issuer reads. The demo DSL defines materials, and the normal type stage unconditionally emits the selected typed material property. The test requires the separately staged funded Part21 Real receiver.

The typed link worst child conversion at root depth is one driver work + two breadcrumb work + 45 Real parsing work + one retained transfer = 49; name append is one driver + one root loan + 46 append work = 48. The maximum supported depth would use 64 for either composition. Rustfmt parsed the fixture; it has not been compiled or run.


## Issued IFC4 entity row

Private stdio-ifc4-entity-row-receiver-delta manifest cbaf589e6cb72951d1a1a7e993c277d604a0a393ca7a5368ffddff5f29e2d87f stages a non-complex IfcEntity receiver bound to its original operation. It retains an issued numeric ID, receives owned name and complete argument aggregate in separate paid turns, transfers only a complete entity, and uses controlled retirement for partial fields. The caller must authenticate row identity and enforce single-member IFC instances; complex IFC instances require another lane.

house-issued-ifc4-entity-row-graph-fixture-delta manifest d047cf41f3d6c6b625d21e97c68ccc3523977ccdeccbaadb418fe6b86cc74bf8 composes the actual Demo House issued IFCLOCALPLACEMENT row through the authenticated name linker, scoped fixed-value paths and aggregate receiver, compares the full IFC4 entity and retires all owners. It is a fixture-driven composition, not yet an autonomous production row linker, and does not assemble or publish a complete snapshot. Both Rust objects parsed with rustfmt. No compiler or fixture execution was performed.
