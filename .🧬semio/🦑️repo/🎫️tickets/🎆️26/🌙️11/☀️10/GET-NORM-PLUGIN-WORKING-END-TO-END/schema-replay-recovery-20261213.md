# Schema Replay Recovery, 13 December 2026

Restored exactly 12 files by checking live SHA-256 immediately before writes and matching restored content to the named local lost preimages. Only the described hunks were applied; no mutation oneof or unrelated files were touched.

- EN 1993 root schema JSON: cases order, lost 1797006307774-000066-g1-m05.
- EN 1993 root TypeScript: cases order, lost 1797049979367-000000-g1-server.
- EN 1993 editor unit test: one isolated transient-fire field metadata test, lost 1797049979099-000000-g1-server.
- EN 1997 root JSON: three precaution properties and SpreadFoundation stable tag metadata, lost 1796968229555-000031-g1-server.
- EN 1997 root TypeScript: precaution fields and reader, lost 1797049975260-000000-g1-server.
- EN 1997 root protobuf and GraphQL: SpreadFoundation order and precaution fields, lost 1796968229555-000032-g1-server and 1796968229555-000029-g1-server.
- EN 1997 snapshot JSON, protobuf and GraphQL: stable tag metadata and foundation declaration order, lost 1796965251907-000002-g1-m06, 1796965251907-000005-g1-m06 and 1797053689744-000000-g1-server.
- EN 1997 diff JSON and TypeScript: footing patch loadCases order, lost 1796968229555-000037-g1-server and 1797049975258-000000-g1-server.

All restored full files match their corresponding preimages byte-for-byte, after the guarded targeted transformations. Targeted Bun witnesses passed 6 tests / 64 assertions across EN 1993 artifact order and EN 1997 precautions, protobuf field identities and footing patch. The restored native editor test was not run. This scoped check does not establish whether other client changes were reverted.

The later EN 1997 friction follow-up restored the snapshot SpreadFoundation reader’s [0,90) domain using one hash-guarded line; the resulting file exactly matches lost preimage 1797049975252-000000-g1-server. The mutation reader and nullable scalar diff GraphQL types were already intact and unchanged. Root and diff schemas do not declare that range, so their readers were not broadened. The focused four-file Bun run 20261213T195002005Z-58186-nctrdc passed 8 tests / 94 assertions.

The later EN 1997 mutation GraphQL and ChangeLoadCasePrecautions TypeScript residuals were replaced with selected generated output after a hash-guarded semantic comparison. The GraphQL AST had the same 210 definitions, field/type and union/enum/directive roster after normalizing declaration order; TypeScript compiler ASTs were equal with comments removed. The focused strict TS/GraphQL projection now reports 215 identical, 3 style and 1 separate ChangeFootingInterface TS drift; GraphQL is 5/5 identical. Existing foundation and precaution tests passed 5/5 with 49 assertions. No protobuf, snapshot or diff source was changed in this step.

The remaining ChangeFootingInterface TypeScript was normalized to generated output after a TypeScript AST comparison. The three prior TypeScript style findings were import-order changes only: root and snapshot named bindings, and the aggregate’s pure leaf-module import placement. Generated output was applied with live SHA guards after comparing all non-import AST and import bindings. The EN 1997 strict projection now has 650 identical, zero drift and one style finding in the mutation aggregate JSON, which was left to its owner. The structural checker reports no EN 1997 findings (9 total elsewhere: 7 type, 2 order). Foundation and precaution witnesses passed 5 tests / 49 assertions.
