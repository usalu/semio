# Font availability preflight

The panel had inferred available font families from paragraph-style definitions. That rejected bundled faces used directly by character styles and accepted arbitrary names merely because another paragraph style used them. Preflight now shares the text renderer's family-to-face lookup and confirms that the face has a font source. The renderer retains its existing default face for a missing family.

OpenType.js independently inspected the actual outline files for Anta, Kelly Slab and Share Tech Mono and the explicit Layout Sans alias. The old Rust classification disagreed on four of the six fixture cases in `20261228T071216518Z-13430-r2wezo`. The new classifier passed all six in `20261228T071243809Z-14596-e4ab3i`. The mounted fixture checks character-style references and reports in English and German. Its full native test and release inclusion are pending.

A separate check verified that gaps between authored style ranges are checked using the default style. Preflight determines coverage once per story using authored UTF-8 byte ranges. Overlap and reordered ranges preserve full coverage, and zero-length styles do not claim text. SQLite reproduced ten coverage cases. The previous condition failed in `20261228T072856749Z-96771-rgktg2`. The new Rust classification and coverage passed together in `20261228T072930957Z-98381-m9d4al`.
