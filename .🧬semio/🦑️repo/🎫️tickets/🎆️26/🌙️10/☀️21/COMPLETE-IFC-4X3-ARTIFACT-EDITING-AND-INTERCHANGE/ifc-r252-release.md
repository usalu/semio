# IFC editor R252 release evidence

R252 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,609,187 bytes with inventory `eee38774cad08e1f2f1326bd80b2160a7b21ad1d15a46ea9be94552b80595ca9`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

IFC2x3 users can copy a shared Identifier before changing it on an eligible occurrence. The owner verifies the selected occurrence has an exclusive directly assigned, single-property set, allocates a local property record and rewires only that set. The exact-source edit supports undo, redo, local draft replay and native IFC download. One active local copy per document is supported at this checkpoint. The retained Wellness IFC2x3 source was used as found. Its upstream provenance has not been independently established.

Stock Firefox and Chromium produced the same edited IFC SHA-256 `d978e0b6a01386c8b983474310b7a2eabe2af055ddfd91cff3d5d2094c288006`. WebIFC 0.0.81 independently verified the selected set #324 references allocated property #715300, its original shared property #323 stays intact, the other three sets retain their original reference, and all 3,463 unrelated records are preserved.

| Verification | Run |
| --- | --- |
| Focused exact Chromium, 14 tests and 82 assertions | `20261229T214102129Z-4889-wttyh1` |
| Exact stock Firefox 162.0.1 with undo and redo | `20261229T214102157Z-4891-rbezpg` |
| Independent WebIFC native downloads | `20261229T214146578Z-7499-fi4jq8`, `20261229T214146578Z-7496-0vabw9` |
| Chromium keyboard, translated accessibility and Axe at 390 and 1280 px | `20261229T214146578Z-7497-bldb1e` |
| Authenticated independent builds and guarded source install | `20261229T214038019Z-3615-v7x1e7`, `20261229T214146578Z-7498-05avd4` |
| Ordinary build, strict TypeScript and independent package match | `20261229T214202576Z-8253-3m5326`, `20261229T214202578Z-8254-nikbzu`, `20261229T214436433Z-16275-gjaraf` |
| Pages stage and independent checkout match | `20261229T214443612Z-16596-0b5dgx`, `20261229T214449010Z-16906-pjbupy` |

[R251 evidence](ifc-r251-release.md) · [Local Identifier boundary](ifc2x3-shared-identifier-boundary.md) · [Production gates](ifc-production-gates.md)

The full exact Chromium suite passed 211 tests and 2,251 assertions across 166 files in `20261229T214509954Z-17941-8f4e42`. Independent receipt verification completed in `20261229T215128731Z-42651-5ybtti` against suite inventory `a1531ba0ef9d63bc721373ceee1f74aab7ed35f279bd446c235ba1a2a40b29a5`.
