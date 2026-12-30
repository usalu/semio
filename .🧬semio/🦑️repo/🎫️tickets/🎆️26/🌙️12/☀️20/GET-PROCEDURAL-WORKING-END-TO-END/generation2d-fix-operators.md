# 🛠️ Flow draw operator fixes

Base: the `g1-m22` rewrite of `✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw` (parent decision). Its operator table, modules, shared cases, d3 oracle and translations are kept. The earlier local version of `🦀️.rs` and its test are superseded (copies in `.cache/f/lost/1797951039046-7f38225ff448` and `…/1797951575122-49b670784db4`).

## What the base already had

Value types on every port (and a test for it), `family`, stroke cap/join/dash, radial gradient, negative and non-finite refusals, en+de names, summaries and channel labels. The audit item `draw.draw.drawing` was wrong: `Registry::finalize` registers it from the schema.

## Missing there, added by `generation2d-fix-operators.patch`

- Angles in degrees, positive counter-clockwise on the y-down page (parent decision): rotate, mirror, skew (degrees, no sign change), arc and sector start and sweep, polar array sweep, text angle, and the `direction` output of point-at. The helper is `values::radians` over `semio_framework_expression::AngleUnit`. Kernel positive is clockwise on screen, so the helper negates.
- Defaults `FRAC_PI_2`/`TAU` become 90 and 360. English and German angle labels carry the unit; `ChannelSpec` has no unit member.
- Refusals of the extension in English and German (`refuse(english, german)`), including SVG path data errors.
- Proof: `🧪️tests/🧫️fixtures/🔣️.json` values moved to degrees and the new sense, `refusesDe` needles checked by `shared_cases_hold`, the d3 oracle converted alike, and `packaged_descriptor_carries_the_registry_manifest`.

No saved example outside the extension uses an angle operator.

## Not addressed

- Stroke miter limit: `StrokeStyle` has no field.
- Messages of `flow_extension_sdk::authoring` readers (`x1 expects …`) and missing inputs are English only; they belong to flow core.
- The packaged descriptor is stale until `repo run @semio-tech/flow-extension-draw-rust:package` (wasm build, not run). The new Rust descriptor test stays red until then.
- Locks: all six tracked locks that list `semio-s-plugin-flow-draw` carry the `semio-framework-expression` edge (checked 20:08).

## Verification

No test has run. Rust needs a verdict: crate `semio-s-plugin-flow-draw` (`🧪️tests/🔬️unit/🦀️.rs`, `🧪️tests/🔬️extension-guest-standalone/🦀️.rs`). TypeScript: `🧪️tests/🔬️oracle/🟦️.ts`.

## Applied

The patch was applied at 16:57 CET after 20 quiet minutes, with `missing.txt` listing nothing in draw. My superseded files were removed: `🚫️refusals`, `🧬️schema`, `🧪️tests/📇️catalogue`, `🧪️tests/🔬️unit/🟦️.ts` and the four fixture folders.

## Second merge (20:05)

`g1-m22` replaced `🔀️arrange/🦀️.rs`, `🧪️tests/🔬️oracle/🟦️.ts` and the shared cases. Their versions are the base: booleans on the kernel's handle operations, the reverse-path oracle and its expected start `[0, 10]`, and the polar oracle fix are theirs. Put back: degrees in rotate, mirror, skew and polar array; bilingual refusals; degree values and `refusesDe` in the cases; degrees in the oracle. `generation2d-fix-operators.patch` is regenerated against that base.

## Third merge (20:02 to 20:07)

`g1-m22` published three waves while merging: translations (group and choice words), the table (single topic manifest, choice controls, font families), geometry, shapes, the unit test and `Cargo.toml`. All are the base; the fixes and the `Cargo.toml` dependency were put back. The descriptor test now expects one topic. Their version labels the rotate, mirror and text angles "radians": `g1-m22` still works to radians and will overwrite these files again unless it takes the patch.

To re-apply after a replacement: `python3 generation2d-fix-operators.apply.py <draw folder>` (`--check` to only report). It is idempotent, leaves their additions alone and lists every anchor it no longer finds; `🧰️values/🦀️.rs` it only checks. `generation2d-fix-operators.patch` is the full difference against their base, reconstructed from the fixes.

## g1-m22 rewrite of 00:29 (not applied live)

A component snapshot was being taken, so the merge is `generation2d-next/02a-draw-merge.patch` (same content as `generation2d-fix-operators.patch`): degrees, two-language refusals including `values`, the `refusesDe` clause and the descriptor test. The unit-test `ColdOwner::into_inner` fix and the arc expansion in geometry are already in their files. `generation2d-fix-operators.apply.py` now merges `values` too. Nothing compiled; `patch` and reading only.
