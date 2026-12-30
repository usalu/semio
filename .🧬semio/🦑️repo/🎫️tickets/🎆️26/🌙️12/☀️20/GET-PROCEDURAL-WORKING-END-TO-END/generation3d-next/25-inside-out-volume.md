# 🙃️ 25: volume of inside-out solids

## Changed
- `brep.measure.inverted-solid` removed: volume and mass properties are magnitudes; inertia and centroid keep the right sign.
- Typed report: `solid_volume_oriented` returns `(volume, inside_out)`; `MassProperties` and `VolumetricMass` gain `inside_out`; `INSIDE_OUT` carries code, English and German.

## Tests
`measurement-laws` fixture (`insideOut`), Rust test and three.js oracle. Nothing was compiled or run.
Verdicts needed: `semio-framework-3d-brep-queries`, `-analysis`, `-engine`.

## Still to wire onto `00-result-notices`
`INSIDE_OUT` for `analysis.volume`, `analysis.massProperties`, `analysis.centroid` (`📏️analysis-measure`) and the engine volume query (`🔍️intersection-evaluation-and-measure`).
