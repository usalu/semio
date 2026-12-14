# Exact I-Section Outline Prerequisite: VM

VM adds one fixed array of twelve I-section points in the existing authored profile owner. Both the warm authored polygon and the warm column/beam profile loop now consume it. Their existing validity policies remain distinct: the profile polygon continues to draw any I-section values and the solid profile loop continues to reject invalid dimensions. The arithmetic and vertex order are unchanged. The fixed array can later feed a bounded beam mesh scanner without repeating geometry.

The staged Rust regression compares every coordinate bit of the House section and two additional valid sections against both warm consumers, checks zero bulges, and checks that invalid web and flange dimensions still produce empty solid loops. The existing column third-party geometry fixture remains in the same suite. Three independent JavaScript shoelace checks matched the analytic area; they do not prove mesh bounds, mesh volume, IFC output, or source funding. The Rust test was not compiled or run, and the cold acceptance gate and writer remain unchanged.

The stage contains the VH version of the authored profile, including its pre-existing rectangle work, because the live file is older. Its other two inputs matched live and VH at checkout. Compose with VH, not as a standalone replacement of a later profile successor.
