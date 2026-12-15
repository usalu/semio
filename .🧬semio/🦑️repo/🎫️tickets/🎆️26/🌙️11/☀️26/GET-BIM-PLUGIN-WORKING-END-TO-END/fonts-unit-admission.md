# Font packer unit admission: 4096 MB estimate and missed reuse

## 1. Where 4096 MB comes from
- Unit `pack_typst_font_assets` is a primary native `bin` link (`strictNativeLinkV1`) with no exact history under its key.
- `predict` in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts` (the `recorded`/`predicted` lines) then prices a cold strict bin at `max(forecast, recorded class ?? final-link budget)`. The final budget of the worker class is 4096 MB. So it is the class default for an unmeasured linked bin, not a learned or declared value.
- Measured peak (telemetry `.cache/b/r/m/build-telemetry/units-darwin-arm64.jsonl`): key `semio-framework-canvas-font-assets@pack_typst_font_assets|host|dev|bin`, peakRssBytes 118767616 (113 MB), 21 lines, wall 303 ms.
- Fix (declared class, schema-first, existing mechanism): added to `unitPeakClasses` in `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🧬️schema/🔣️.json` the entry `semio-framework-canvas-font-assets / pack_typst_font_assets / binary / 114 MB`. The cold forecast is now `max(1.x * 114 MB, floorBytes 256 MB)`, well under the 768 MB grant, so no grant growth and no `[admission-tempfail]`.
- Tests: fixture case in `host-capacity/🧪️tests/🦀️cargo-grant/🧫️fixtures/🔣️.json` (`recordedPeaks`), run via the existing cargo-grant test (24 pass); new `admission/🧪️tests/🧭️recorded-bin/🟦️.ts` (2 pass).
- Rejected: reusing history across profile/LTO/CGU for bins. `🧬️sibling` test requires that a unit never inherits a peak of another codegen-unit setting (11339 MB 1-CGU row), and sibling rows include `check` rows that underestimate a link. Left unchanged.

## 2. Why the playground did not reuse the `repo cargo` unit
Intentional, not a key bug:
- The earlier run (`.cache/f/runs/20261214T003811347Z-70056-g6610e`) was `cargo build` under the `dev` profile (`Finished dev profile`), no `--configuration=prototype`.
- The playground compiles under profile `prototype` with `-C lto=off -C codegen-units=256` (rustc line in `playground.log`), out dir `.cache/b/r/m/u/l/q2e1a2e/prototype/...`. Profile, LTO and CGU are part of the unit key (`unitKeyV1`) and of the rustc flags, so the artifact differs and `unit:lookup-fleet-miss` is correct. The `dev` telemetry row also does not serve as exact history for the `prototype+lto-off+cgu-256` key.
- `playground-attempt3.log` (16:26) predates the `dev` run (16:55); the later `playground.log` (17:17) shows `unit:restore-local` for the registry crate `typst-assets` (prototype lane, reused) and only the packer bin refused.
- Next successful prototype build records the exact `prototype+lto-off+cgu-256|bin` row; with the declared class, the first build no longer needs it.
- To share the unit with `repo cargo`, run it with `--configuration=prototype`.

No cargo/rustc was run.
