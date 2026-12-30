# IFC editor R262 release evidence

R262 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,623,459 bytes with inventory `f6f603eb2ceda2c7b161bf6affef59a51794c2d92dab02f6877df6cca1215687`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

IFC4 private labels return unchanged for valid equal submissions. Live no-ops preserve Undo and Redo. A saved R259 draft with a recorded equal edit retains its history through a replay route with the same schema and ownership proof. Independent WebIFC 0.0.81 verified byte-exact no-op export and the single property changed by a positive edit. [History evidence](ifc4-label-noop-r261.md)

An equivalent filling thickness consumes the submitted draft and preserves later input, other drafts and valid edit history. [Filling evidence](ifc-filling-noop-release.md)

Reference-axis discovery checks for an actual product definition shape before querying catalog subtypes. The original grid used 36 subtype calls instead of 525. A derivative with 10,000 unreferenced points used 36 instead of 10,525. Both returned identical lines, tags and world endpoints. Timing samples do not establish an elapsed speedup. [Axis inspection evidence](ifc-axis-carrier-filter-report.md)

Exact Chromium filling, opening and grid regression passed 5 tests and 39 assertions in `20261229T224039297Z-47536-odvkuf`. The first IFC4 focus group passed live labels, worker replay and Identifiers but lacked the R259 fixture path for old draft setup. The corrected group passed actual saved-draft and Worker replay in `20261229T224119390Z-57773-utnft2`, 2 tests and 12 assertions. Independent WebIFC passed `20261229T224144791Z-64710-l7sunm`.

Strict virtual TypeScript and independent package authentication passed `20261229T224020516Z-42492-qqg4ia` and `20261229T224031239Z-44893-kfsspx`. The guarded install, ordinary build, strict TypeScript and independent package match passed `20261229T224144409Z-64640-u3cp3r`, `20261229T224144704Z-64708-oivw9b`, `20261229T224144706Z-64709-50809r` and `20261229T224158005Z-67274-ubv3nv`. Pages staging and verification passed `20261229T224214454Z-71593-8xffcg` and `20261229T224214927Z-71691-2ek47s`.

[R261 evidence](ifc-r261-release.md) · [Production gates](ifc-production-gates.md)

The full exact Chromium regression passed 242 tests and 2,488 assertions in 191 files (batch `20261229T224622676Z-38032-xih3rg`, verifier `20261229T225343374Z-34881-516owd`), case inventory `5646241922aa9e16aa5591ab6a49c5f598d4c4491561079137b5b1141979ce59`.
