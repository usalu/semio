# test-contract g5-print-A: `🧬️native-chart-grammar`

Case: `🧰️framework/🛍️products/📓️print/🧪️tests/🧬️native-chart-grammar`

## What the case became

- Feature `🥒️.feature`: tags `@capability-viz-native-chart-grammar`, `@oracle-d3-scale`, `@comparison-viz-probe-v1`; 32 scenarios, all `@level-long`, `@mode-differential` except `plane-vector-rejections` and `flow-map-selectors` (`@mode-error`). The 18 legacy scenarios, the three nested features (`🌧️surface`, `🚀️physics`, `🌧️surface/🌊️range`, now `surface-windows`, `physics-windows`, `surface-ranges`, the outlines became tables inside one scenario) and the default-pipeline segments that had no scenario (scale controls, theme palette, fallbacks, network family, guide minor ticks, font/legend/financial, native emission, diagram/spatial/planning, scientific, process/domain, geo/spatial data) each have a scenario id; every id has a handler in the adapter (checked by diff).
- Adapter `🟦️.ts`: `export default defineTestAdapter({ implementation: "typescript", … })` appended to the existing grammar run. A scenario id maps to a list of existing `compileNativeGrammar(execution, false, <phase>)` phases (or a direct export for the three vector/flow admissions). One compilation per scenario per process (memoized, serialized); the subject handler returns what the compiled TeX probe published, the oracle handler returns the D3/CSS/AJV/physics value each comparison was made against.
- Recording: `🧰️grammar-kit/🟦️.ts` `equal()` now records `{label, actual, expected, tolerance}` into a collector (`recordObservations`, `observationProjection`); the in-phase assertion still throws on mismatch. A published value inside its authored tolerance is projected as its reference value, so profile `viz-probe-v1` compares the verdict of that tolerance exactly. Assertions made through `deepStrictEqual`/`throw` (about 53 sites) are not recorded; they still fail the phase, and the projection carries `completed: true` for them. This is the honest limit of the oracle for those checks (the reference sits inside the phase, not in a separate handler).
- `compileNativeGrammar(execution, native, phase = process.env.PRINT_NATIVE_GRAMMAR_PHASE)`: phase is now a parameter (env default keeps `repo` script-command behaviour). The inline default-pipeline segments were extracted unchanged into exported `compileNativeMarkGrammar`, `compileNativeDetailOrderGrammar`, `compileNativeCoordinateGrammar`, `compileNativeScaleControlGrammar`, `compileNativeThemeControlGrammar`, `compileNativeScaleFallbackGrammar`, `compileNativeNetworkFamilyGrammar`, `compileNativeGuideMinorGrammar`, `compileNativeEmission`, with matching phase names (`marks`, `detail-order-color`, `coordinates`, `scale-controls`, `theme-controls`, `scale-fallbacks`, `network-family`, `guide-minor`, `native-emission`, `font-legend-financial`). The default pipeline calls them in the original order.
- Oracle manifest: `viz-native-chart-grammar` added to the `d3-scale` entry's `capabilities` in `print/🔮️oracles/🔣️.json` (profile `viz-probe-v1` was already declared). No new dependency.

## Moves (stray content)

- `🔣️.json`, `🖼️image.png`, `➡️arrows.json` -> `🧫️fixtures/`; `💹️financial/🔣️.json` -> `🧫️fixtures/💹️financial/🔣️.json`; `🌧️surface/🔣️.json`, `🌧️surface/🌊️range/🔣️.json`, `🚀️physics/🔣️.json` -> `🧫️fixtures/🌧️surface/`, `🧫️fixtures/🌧️surface-range/`, `🧫️fixtures/🚀️physics/`. All imports in the case's phase modules updated.
- Outside-case references updated: `🧪️tests/🧬️chart-mutations/🦀️.rs` (6 `crate::text("…native-chart-grammar/🔣️.json")` paths now `…/🧫️fixtures/🔣️.json`; the file is group-owner's, edit limited to those paths) and `🔨️modules/🖨️tectonic-template-compilation/📋️intent/🧪️tests/🔣️.json` (image source path).
- `🎨️paint/` and `📥️emission/` (modules with their own `🧬️schema` and legacy `🧪️tests`) left the case: now `print/🔨️modules/🎨️native-pdf-paint/` and `print/🔨️modules/📥️native-emission/` (`🟦️.ts`, `🧬️schema/🔣️.json`, `🧪️tests/🔣️.json`, `🧪️tests/🟦️.ts`), relative imports fixed; importers fixed (the four phase modules, the root run, `📦️artifacts/📥️material/🧪️tests/🟦️.ts`). The two legacy bun tests were moved, not converted: they remain unmanaged legacy tests of their new modules (no feature/oracle), same count as before.

## Verification

- Structure: case dir now holds only `🥒️.feature`, `🟦️.ts`, `🧫️fixtures/` and adapter-only module folders; scenario ids in feature and adapter identical (32 = 32).
- Probe: `repo tools exec bun -- contract-probe.ts native-chart-grammar` was started but still waiting for machine capacity when this report was written (output `🗑️generated/test-contract/g5-print-A/probe1.txt`). Unverified: blocking=0, `repo typecheck`, `test-parity --case native-chart-grammar` (long level; each scenario compiles with Tectonic twice at most, once per process).

## Remaining risks

- Source-text laws (`📦️artifacts/🎛️operation/🧪️tests/📥️grammar`, paint `calls===40`) were kept satisfied by construction (no new scratch names, no new paint calls) but were not run.
- The oracle handler re-uses the compilation that the subject performs: independence is that of the D3/CSS/AJV values inside each `equal()` call, not a second compilation.
