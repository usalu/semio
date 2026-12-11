# EN 1993 Schema Closure Measurement

The repository source-closure API measured root schema 5 files / 249235 bytes / 214 active lines; model JSON schema 2 / 178519 / 5; diff JSON schema 2 / 171291 / 5 (run 20261211T034100259Z-67399-gj3zqf). The older fixture records 362609, 317565 and 286630 bytes respectively.

The live root JSON (132523 bytes) is semantically identical to the SHA-verified 244450-byte retained version. The live diff JSON (171074 bytes) is semantically identical to the verified 286413-byte version. Snapshot JSON (178300 vs 317346 bytes) differs only in the CaseRow entryId UI description: live correctly names EN 1993 while retained incorrectly names EN 1994. Thus the large JSON byte differences are formatting, aside from that wording correction.

The root closure differs for another reason: its live proto is 345 bytes shorter and lacks case field 38 and the CaseRow, CaseNumber and CaseText messages; its live TypeScript is 1102 bytes shorter and lacks cases, those interfaces and corresponding readers. Verified retained versions contain them. Together these 1447 bytes exactly explain the rest of the root closure delta. Root Rust, GraphQL and JSON contain cases. No production schema or policy was edited in this audit.

After authorization, restored the exact SHA-verified root TypeScript and Protobuf case surfaces. The production wire parser preserved a populated case and refused missing or malformed cases (run 20261211T034310118Z-71845-2phn7k). Independent Draft 7 validators for root and snapshot agreed on those three cases, and the Protobuf tag and message types were checked (run 20261211T034323267Z-72356-hc9734). The new root closure measures 250682 bytes, 5 files and 214 active lines; other closures remain unchanged.
