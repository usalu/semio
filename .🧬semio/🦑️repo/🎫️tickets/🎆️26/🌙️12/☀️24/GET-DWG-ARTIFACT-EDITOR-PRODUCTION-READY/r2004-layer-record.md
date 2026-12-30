# 🎨 AC1018 layer and baseline control records

An isolated AC1018 layer record encoder writes inline codepage text, the R2004 common table fields, flags and CMC color, then layer-control, xref, plot-style and linetype handles. It explicitly refuses xrefs, extended data, reactors, extension dictionaries, material, missing required handles and other unrepresented state. The logical record does not retain the old 64-flag or xref index, so this slice emits only the non-xref profile. It does not activate the full-file writer.

The Open Design specification section 20.4.54 defines those version-specific fields and places material at R2007; LibreDWG's layer specification independently places plot style and linetype handles in the R2004 stream and the later visual style at R2013. The two sources disagree about an extra unknown handle: LibreDWG and the existing R2004 reader do not consume one. Independent whole-file validation remains necessary to settle this for generated files.

The neutral layer fixture is a complete framed layer 0 with ACI 7, plot style 0x0f and linetype 0x16. A separately implemented JavaScript bit parser verified every field and the handle boundary. A Rust regression compares bytes and calls the existing R2004 reader, including refusal of a material handle. Neither native regression nor third-party binary parser has run.

The control encoder also accepts STYLE_CONTROL and LTYPE_CONTROL; the latter writes its BS count and ByBlock then ByLayer hard-owner handles. Their neutral fixtures were independently parsed. LibreDWG's control specification confirms this order. The existing generic R2004 control dispatch reaches these profiles. The full-file guard remains intact.

Sources: [Open Design specification](https://static.opendesign.com/files/guestdownloads/OpenDesign_Specification_for_.dwg_files.pdf#page=160), [LibreDWG specification](https://github.com/LibreDWG/libredwg/blob/master/src/dwg.spec).
