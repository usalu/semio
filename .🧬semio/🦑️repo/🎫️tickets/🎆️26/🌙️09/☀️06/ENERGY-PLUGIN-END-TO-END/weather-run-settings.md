# Weather and run settings

`A` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`

## Readable state for the results window

All in crate `semio_s_artifact_energy_model_session` (`A/🧵️simulation-session/🧾️record/🦀️.rs`):

- `run_record(progress: &ToolRunProgress) -> EnergyRunRecord { weather: Option<EnergyRunWeather>, settings: Option<EnergyRunSettings> }`
- `EnergyRunWeather { source: EnergyWeatherSource, hours, latitude_deg, longitude_deg, elevation_m, mean_dry_bulb_c, minimum_dry_bulb_c, maximum_dry_bulb_c, direct_normal_kwh_m2 }` (all but `source` are `Option`)
- `EnergyRunSettings { zone_timestep_minutes, system_timestep_minutes, warmup_days }`
- `results_staleness(state, run.identity.base_revision, current_revision, &record, current_settings) -> EnergyResultsStaleness { document, settings }`, `.outdated()`; `current_revision` is `doc.render_operation().map(|o| o.canonical_base_revision)`
- `EnergyWeatherSource::{Linked, DenverTmy3, SyntheticTestClimate, HeatingDesignDay, CoolingDesignDay}`, `.label()` (en, de)

## What was built

- Every weather choice is the document's `weatherLink` (undoable, replicated, no schema change). Built-ins use reserved artifact ids: Denver TMY3 (real weather, embedded from the BESTEST fixture), synthetic test climate, heating design (-10 °C constant), cooling design (35 °C constant, sun 08-17 h).
- One run path `EnergySimulationRunJob::for_document`: no link or wrong dialect is refused with an English and German fault; only an explicit choice reaches synthetic weather.
- Design conditions select `SimulationEnvironment::{HeatingDesignDay, CoolingDesignDay}`, the only design-day behaviour the engine has (fixed temperatures).
- Localized run reasons for unresolved, unreadable, out-of-order and incomplete weather.
- The run writes its weather and settings into the step log; `run_record` reads them back.
- Simulation window: required/outdated status, "Run again", built-in choices, address field, "Import EPW file…" (the shell's Open File verb), clear, preview.
- Bundled examples carry the Denver link (picker documents and `SetActiveExample`).

## Left out

- Sizing controls: the run uses `SizingConfig::default()`; the HVAC agent owns sizing. Output variable selection: not read by the engine; belongs to the published series.
- Listing the space's EPW artifacts: a guest has no directory query. Picking is the built-ins plus the artifact address.
- Import creates a new EPW artifact through the shell; the user then pastes its address. It does not bind automatically.
- Preview of a linked artifact appears only after a run has read it, without the location name (step arguments are numbers).
- A change of a linked EPW artifact itself (head pin) does not mark results outdated.
- `Model::validate` before a run: owned by the engine validation agent.

## Tests

Added: session `🧵️simulation-session/🧪️tests` (refusals, built-in links, different weather gives different meters through `for_document`, linked equals built-in for the same file, design conditions, unreadable file, staleness), fixture `🌦️weather-sources`; window tests and `weather-states.json`; EPW summary test with fixture `📈️summary` and a `csv` crate read; example weather assertion in the editor definition laws.

Run so far:

- `python3 -I 🧪️weather-summary-oracle.py <denver.epw>` equals `📈️summary/🔣️.json`. This compares two readings made outside the Rust code; the Rust side is not run yet.
- `repo tools exec rustfmt -- --edition 2021 --check <file>` on five roots: parsed without errors. No type check.

## Not verified (build pause)

Still to run, one at a time: check and test of `semio-s-plugin-energy-epw`, `semio-s-artifact-energy-model-session`, `semio-s-artifact-energy-model-editor-edit`, `semio-s-artifact-energy-model-editor`. Nothing Rust has been compiled. No wasm build or browser run.

## Files

Under `A`: `🧵️simulation-session/{🦀️.rs, 🧵️run-job/🦀️.rs, 🌦️weather/🦀️.rs, 🌦️weather/📚️sources/🦀️.rs (new), 🧾️record/🦀️.rs (new), 📦️packages/🦀️rust/Cargo.toml, 🧪️tests/🔬️unit/🦀️.rs, 🧪️tests/🧫️fixtures/🌦️weather-sources (new)}`; `✏️editor/🎭️modes/✏️edit/{🪟️windows/⚡️simulation/🦀️.rs, its tests and weather-states.json, 📦️packages/🦀️rust/Cargo.toml}`; `✏️editor/{🖥️editor-impl, 📚️examples-and-manifest, 🧮️reduce-and-helpers}/🦀️.rs`; `✏️editor/🧵️simulation-session/🔣️.json`; `✏️editor/🧪️tests/🔬️unit/🧰️definition-and-vocabulary-laws/🦀️.rs`; `🧬️schema/📸️snapshot/🧬️original/📜️carrier/🦀️.rs` (two weathered-document helpers).
Under `🧩️extensions/🌦️epw`: `🦀️.rs` (`WeatherSummary`, `summarize`), `🧪️tests/🔬️unit/🦀️.rs`, `🧪️tests/🧫️fixtures/📈️summary` (new).
Nothing under `📮️publication`, `📊️results` or `📌️panels`. `✏️editor/🎚️config` is unchanged.
