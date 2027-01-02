# SVG pattern and effect bounds audit

No additional bounded defect was confirmed in this pass. The TypeScript SVG writer passes a node transform to `includeArcExtremaV1` to choose transformed extrema, but that helper returns local coordinates; the writer then transforms those coordinates once. The Rust writer obtains already transformed bounds and includes them directly. The apparent double-transform is therefore not a defect.

A Sharp comparison of a user-space image pattern with `x=2` and the equivalent `patternTransform=translate(2 0)` gave identical pixels (run 20270101T062132184Z-59324-95f7fc), consistent with the import projection folding tile origin into the pattern transform. Existing 109-test SVG suite includes pattern fill and stroke export/import and Sharp raster cases (run 20270101T061756855Z-4389-7ds4ey). The earlier asymmetric cubic object-bounds gradient comparison also passes Sharp.

A known unsupported case remains: imported image patterns with non-unit fill or stroke opacity are retained at full pattern opacity and a style-loss notice is recorded. Draw pattern paint has no independent opacity field; preserving it exactly needs an authored paint/schema and rendering change, which is outside this focused codec-only task. No production files were changed in this audit.
