# Standalone IFC Pages R203

The Pages checkout held eight byte-verified files, 6,490,016 bytes and inventory `198cc18917ff8eaf84180bde00cfc99b686c7a46e7c034ea02dafb48580ab291`, staged December 29 at 15:50 UTC.

The IFC4.3 inspector edits native volumetric flow rates and displays explicit or project derived units such as m³/s. For an unnamed compound unit, the label uses the recorded SI factors and exponents. Unsupported constituents leave the number and reference intact without a synthesized unit. Export only replaces the edited STEP values.

- Exact Chromium passed the two flow edits and six earlier MEP edits, including German decimals, all visible units and native export, 2 checks and 18 assertions `20261229T155005594Z-83218-v3rjlx`.
- Ordinary tests passed 14 checks and 146 assertions `20261229T154943432Z-82284-wih9ny`. WebIFC verified both scalar values and types, the derived unit enum and both exponents. Before support, both flow cases had no scalar row `20261229T154847377Z-80664-47nn9x`.
- Ordinary builds `20261229T154958101Z-82985-lm0160` and `20261229T154957656Z-82986-as8j5s`; authentication `20261229T155005594Z-83219-c36704`; strict TypeScript `20261229T154958031Z-82984-ccffh4`; stage `20261229T155024304Z-83939-r040sl`; independent installed comparison `20261229T155024709Z-83972-rpgokj`.
