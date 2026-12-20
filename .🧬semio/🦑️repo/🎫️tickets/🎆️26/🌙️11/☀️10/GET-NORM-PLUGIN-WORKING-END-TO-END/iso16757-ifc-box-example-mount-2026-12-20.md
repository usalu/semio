# ISO 16757 IFC Box Example Mount

Mounted the existing `ifc_box` example in the examples crate and added its source to the ISO editor catalogue. Its stable ID is `ifc-box`, matching the asset directory and the other examples’ ID convention. The source supplies DSL, as do the existing demo and broken examples. The asset directory also contains a pack twin and no JSON twin; this change does not mount pack bytes as an example source.

After the edit `repo examples verify norm` returned `[examples.verify] ok (norm)`. The real examples crate pack/JSON twin law was attempted through `repo cargo` but refused before compilation with `stale-binary-contract`; the background installer was still running. Existing independent EN1991 Python pack inspection decoded the IFC-box pack envelope and 56 symbols, including `cat.ifc-box` and `geom-ifc-box`. Its reader cannot decode tag 16 in this record, so this is not evidence of full DSL/pack equivalence.
