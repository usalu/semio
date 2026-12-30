# R106 multiple slab openings candidate

The checkout serves the independently verified R104 build while R106 is verified in isolation. R106 creates more than one strictly disjoint rectangular through-opening in a supported editor-authored slab. History records each cut separately. The shared source overlay is held for the managed build's source freeze.

## Evidence

- Frozen R106 bundle inventory `0b975b52b89449acae1edb8ea85f3ea69a1467a3c7283d795e6342a505096757`, eight files and 6,280,567 bytes. Build `20261228T052322481Z-90485-mt3n62`, inventory `20261228T052334245Z-90928-tw30m8`.
- Frozen source plan `ab893991d9cbbed8e508110a9b27e71574f29db241cda60ffad196bc1626f8fc` covers four changed existing files and two guarded creates, with three existing equal-byte rows. Verified against the shared source without writes in `20261228T052810429Z-802-r0y94q`.
- Final standalone neutral candidate checks passed 8 cases and 77 assertions in `20261228T052204397Z-87872-jdsbwa`, with the independent WebIFC oracle in `20261228T052212463Z-88129-alcehd`.
- The earlier integrated bundle passed 49 assertions in the browser in `20261228T051935087Z-82721-sic9ci`. The two independent STEP cuts gave 2.0000000298 m³ and 52 triangles in WebIFC. Original host #21, opening #36 with relation #37 at −1 m, and opening #48 with relation #49 at +1 m were independently checked in `20261228T052025438Z-84404-9jylyl`.
- The final inventory differs from the earlier integrated bundle at `app.js`, `index.html` and `loader.js` (`20261228T052719435Z-98676-i7yned`). Earlier browser evidence is attributed to the earlier bundle.
- The initial 390 px check clicked the German summary while the previous asynchronous creation could still hold the editor lock. It timed out waiting for the field (`20261228T052334244Z-90929-6v2748`). The updated check waits for the export/control lock to clear, targets the direct localized summary, and then waits for the field (`20261228T052744553Z-99703-nork6r`). The form is already scoped to slab selection, as recorded in [the static audit](ifc-slab-cut-form-audit.md).
- Final pinned release acceptance with deterministic rebuild, strict types, shared regressions, native files, WebIFC, actual browser editing and the corrected mobile check is queued under `20261228T052801276Z-470-e8uxwm`.

The exact final R106 bundle passed the corrected 390 px Chromium check with English/German value retention, German overlap feedback and zero axe findings (`20261228T053056598Z-7048-qerm40`). The browser and local server were closed after the check.

The exact final R106 desktop browser passed 49 assertions on actual creation, overlap refusal, raster updates and byte-exact history (`20261228T053935487Z-25171-i4bsdf`). WebIFC evaluated the IFC emitted by that exact run in `20261228T053951337Z-25663-76kami` and measured 2.0000000298023224 m³ and 52 triangles. It found openings #36 and #48, relations #37 and #49, at −1 and +1 m. The full pinned release suite remains queued.

Full pinned R106 release gate passed `20261228T052801276Z-470-e8uxwm` with deterministic build, strict TypeScript, 71 cases and 693 assertions, focused two-cut IFC and mobile axe. R107 subsequently superseded the need to stage R106 separately.
