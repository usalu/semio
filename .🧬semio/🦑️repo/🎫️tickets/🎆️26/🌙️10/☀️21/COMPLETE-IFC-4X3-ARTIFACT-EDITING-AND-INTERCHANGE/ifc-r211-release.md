# Standalone IFC Pages R211

R211 was staged December 29 at 16:56 UTC. The local checkout has eight byte-verified assets totaling 6,507,681 bytes. Inventory SHA-256 `329908dd985049e1fd24c83f60d1728de1a979b1aee5df52a469c9e1a9606929`. The user retains commit and push.

The IFC4.3 custom property form now authors IFCLOGICAL as True, False or Unknown while Boolean stays two-state. The logical control starts at Unknown and retains the chosen state through a language change. A created property appears in the normal occurrence inspector and uses existing history and native IFC export.

- Neutral schema and TypeScript tests passed 8 cases and 61 assertions with Ajv validation, serialized values, exact inverses and malformed-value rejection `20261229T165432824Z-23850-qtthws`. The neutral pre-change case failed at schema admission `20261229T165255333Z-14564-qss2d3`.
- Chromium authored all three states in one occurrence set, checked English/German labels and Boolean isolation, undid and redid the individual edits, and reopened the native IFC byte for byte. Existing property authoring passed too, totaling 2 tests and 39 assertions `20261229T165602043Z-32274-rpspa4`. R210 lacked the authoring option `20261229T165333775Z-18094-r7ggjg`.
- WebIFC 0.0.81 independently parsed the 1,282-byte browser download and read the private DecisionLog set on occurrence #16 with three IFCLOGICAL wrappers, representing true, false and unknown `20261229T165611948Z-33392-5uqdeu`. Download SHA-256 `7510d6103415ce9a166cca7a21568973e67c66e7120f3a0c02d21fbc3d2122e2`. This is a focused interchange check.
- Strict TypeScript `20261229T165432796Z-23848-z5asb1`. Two ordinary builds `20261229T165432796Z-23849-8evi6g` and `20261229T165512450Z-27503-lp1wai`. Authentication `20261229T165528919Z-29050-gt09xh`. Guarded stage `20261229T165621096Z-34428-eedcyl`. Installed-byte comparison `20261229T165643233Z-37556-x6a63j`.

R210 passed 113 managed Chromium tests and stock Firefox verified its IFC4 and IFC2X3 logical edits. [R210 release evidence](ifc-r210-release.md)

The staged R211 logical authoring controls passed keyboard, accessible name and axe checks at 390 px in English and German `20261229T170258007Z-17690-imuhag`.
