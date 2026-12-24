# Results window and published figures

## Booking purchased energy (for the HVAC agent)

| What | Where |
| --- | --- |
| Type | `semio_s_plugin_energy_engine_results::ledger::Ledger::book(carrier: Carrier, end_use: EndUse, watts: f64)` |
| Carriers | `ledger::Carrier::{Electricity, NaturalGas, DistrictHeating, DistrictCooling, OtherFuel}` are purchased; `IdealHeating` and `IdealCooling` are loads, never fuels; `OnSiteGeneration` |
| File | `E/🧾️results/📒️ledger/🦀️.rs` |
| Call site | `E/🧪️sim/🔍️pipeline/🦀️.rs`: `record_zone_hour` (per zone) and `step_ledger_hour` (facility) |

`watts` is the mean power of the open hour with zone multipliers already applied. Every carrier and end use
can be booked; nothing needs to be declared or admitted first.

`record_zone_hour` books `ZoneState::purchases()` times the zone multiplier, `step_ledger_hour` the
building-level purchases once.

## State

The ledger is the only source of energy figures: `Results.meters`, `MeterTable`, `Meter` and the engine's meter
stages are removed, and `Results.ledger` carries the image. Nothing has been compiled since the coordinator's
first build, so neither this removal nor the earlier fixes are verified. No test has run. A parse-only
`repo tools exec rustfmt --check` after the removal stayed idle for over 8 minutes without output and was stopped.

`semio-s-artifact-energy-model-editor-results` has the test comparing summary, counter figures, monthly table, CSV
and HTML report with the ledger (`summary_counters_csv_and_report_state_the_ledgers_figures`): a tripled zone with
capped ideal loads, an electric baseboard, hot water and refrigeration.

| Former reader of the meter table | Now reads |
| --- | --- |
| BESTEST `project` (annual heating and cooling, peaks) | `Results::figures().zones[0]`, loads and peaks |
| Simulation run counters heating and cooling Wh (`🧵️run-job`) | `ledger::end_use_kwh`, purchased plus ideal, multipliers applied |
| Encoded run output (`RESULTS1` commit census and writer) | the meter block is removed |
| Checkpoint and restore (`meter_count`, facility PV cursor) | ledger hours and ledger cursor |
| Retirement, close, admission census, identifier byte census | meter entries removed; the ledger bytes are released |
| Sim tests (conduction balance, hourly series integration, determinism), session tests | ledger figures |

## Electricity balance

The ledger carries six building-wide flows beside consumption and on-site generation (`ledger::Flow`, fed by
`Ledger::record_flow` in `step_ledger_hour`): grid import, grid export, battery charge, battery discharge, storage
losses and change in stored energy. Import = consumption - generation + export + storage losses + change in stored
energy.

- To get losses and stored energy, the kernel now records `DeliveredEnergy::{battery_loss_w, battery_stored_w}`
  from each battery's state of charge (`🌰️kernel/{⚙️config-and-state, 🧰️kernel-helpers,
  🏭️commit-and-secondary-systems}`, a change in the HVAC agent's files; no physics changed).
- Site energy and EUI stay on consumption and say so. Electricity cost and demand charge apply to the grid import.
  Export revenue needs its own price (`electricityExportPerKwh`), none is assumed. The comparison shows the grid
  import peak and cost less export revenue.
- Shown in the window sections `electricity` and `electricityMonthly`, both CSVs, the HTML report and the hourly
  traces. The ledger grows by 24 bytes per run hour.
- Test: `the_shown_electricity_figures_balance_and_cost_applies_to_import` (sunny design day, PV, battery, zone
  multiplier).

## Primary energy and emission factors

No factor is assumed. `ledger::Factors` (`E/🧾️results/📒️ledger/🌿️factors`) holds one optional factor per kind and
supplied carrier with its source; the window stores it in `factors`. Primary energy and emissions appear only when
every supplied carrier has its factor, otherwise the missing carriers are named. Electricity factors apply to the
grid import (on-site generation used on site counts zero, export is not credited), the others to consumption. Ideal
loads are filled by no preset. `SourceEnergyFactors`, `EmissionFactors`, `EnvironmentalMetrics`, the engine's
"Source Energy Use Intensity" row and the `environmental` export sheet are removed.

| Preset | Values | Read from, on 2026-12-23 |
| --- | --- | --- |
| `gmodg4` non-renewable primary energy | electricity 1.8, natural gas 1.1 | https://www.gesetze-im-internet.de/geg/anlage_4.html, table rows 9 and 2 (Fundstelle BGBl. I 2020, 1775); law "zuletzt geändert durch Art. 4 G v. 23.7.2026 I Nr. 226" |
| `gmodg9` emissions, g CO2e/kWh | electricity 560, natural gas 240 | https://www.gesetze-im-internet.de/geg/anlage_9.html, Nummer 3, rows 12 and 2 (Fundstelle BGBl. I 2020, 1788-1789) |
| `energyplus` source energy | electricity 3.167, natural gas 1.084, district heating 1.084/0.3, district cooling 3.167/3.0, other fuel 1.0 | EnergyPlus v25.2.0 `src/EnergyPlus/OutputReportTabular.cc`, lines 2814, 2815, 2823, 2826, 2827; derivation of the district values at lines 8367 and 8370 |

Not offered: district heating, district cooling and other fuel in the GModG presets (annex 4 and 9 state no single
value for them), and any EnergyPlus emission preset (none was read in its source). The GModG was formerly the GEG;
a later amendment may replace annex 4, which was not checked beyond the text published on the day above.

The factor change was not format-checked: `repo tools exec rustfmt` did not get machine capacity.

## What was built

| Item | Where |
| --- | --- |
| Result ledger: one fixed-layout image per run, filled hour by hour, read through reads of at most 64 bytes | `E/🧾️results/📒️ledger` |
| Carriers kept apart: purchased fuels, ideal loads (a load, never a fuel), on-site generation; thermal loads delivered to zones | same |
| Summary rows: per fuel, ideal loads, site and source energy use intensity over all of them; no invented cost or LCCA | `E/🧪️sim/🔍️pipeline` |
| Floor area from zone geometry (was volume / 3); zone multiplier applied to totals; duplicate `Facility Heating` meter removed | same |
| Lighting, equipment and convective gains retained per zone and metered | `E/🌰️kernel` (zone preparation and `ZoneState`) |
| PMV corrected to ISO 7730 Annex D (it lacked both respiration terms); the coordinator reports the Rust table test passed | `E/🛋️comfort` |
| Tariff bill with time-of-use, demand, ratchet and fixed charge, used by the window | `E/💰️economics` |
| Series chosen by the model's `output_variables`; unknown names are listed in the run | ledger `requested_series` |
| Run findings (`coverage_findings` of the captured run model) travel in the payload | ledger `Approximation` |
| Payload: `ESF2` surface index followed by the ledger; `ESF1` writer, decoder and the 8,192 row limit removed | `A/🧵️simulation-session/📮️publication` |
| Publication cadence: at tier changes, at completion, and when the run has advanced `max(24, last/2)` hours | `🧵️run-job` |
| Chart window kit (lines, stacked columns), domain neutral | `🧰️framework/.../🪟️window-kits/📈️chart` |
| Tables, charts, CSV (summary, hourly), HTML report, comparison, English and German | `A/✏️editor/📊️results/📑️report` |
| Results window, second tab beside the 3D model, with its own window config | `A/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results` |
| Export through `Effect::DownloadMediaExport`; verbs `set-results-view`, `keep-results-run`, `discard-results-runs`, `export-results` | commands, `🧮️reduce-and-helpers`, `🎛️retained-commands` |

The window has these sections: annual summary, monthly end use, electricity balance (annual and monthly), hourly values (building or zone, quantity,
whole run / month / week / day), load duration curve, zone heat balance, peaks, comfort hours, run comparison,
ignored and approximated content, energy prices, primary energy and emission factors, primary energy and emissions. A banner shows outdated, partial, weather used and the number
of findings. Every chart has a table below it; tables page at 24 rows.

## Choices worth checking

- Site energy and the headline EUI count ideal loads as district energy, as EnergyPlus does. Purchased energy is
  stated separately. Ideal loads are never priced.
- Comfortable means PMV within ±0.5 for a 1.0 clo or a 0.5 clo occupant at 1.1 met and 0.1 m/s, over all run
  hours (occupancy is not considered).
- Unmet hours: load left undelivered above 1 W at the last substep of the hour, not a setpoint deviation.
- The zone balance closes by construction: its last row is the remainder (outdoor air exchange and storage).

## Changes in other owners' files

- `E/🌰️kernel/🧾️coverage`: `output_variables` is now `Honoured`, its finding and texts removed, fixture updated
  (I made this change). The selection is wired (`LedgerPlan::from_model` calls `requested_series`, the only
  series published), but like the rest it is unrun. `zone-multiplier` text now says totals are scaled.
- `A/🧵️simulation-session/{🦀️.rs, 🧵️run-job}`: ESF1 removal, window id, cadence.

## Not done

- Time scrubbing that recolours the 3D surfaces. Monthly per-surface snapshots would fit the limits (16 bytes per
  surface and month); it is not built. The 3D window has no time selection, and one needs view state in
  `🎚️config` or the 3D window, which belong to other owners.
- The results window config has JSON schema, Rust, text and binary codecs and one law test, but no oracle
  manifest or committed mutation vectors, and no TypeScript, proto or GraphQL schema. A repository census may
  require them.
- No hover readout on charts; values come from the tables and CSV.
- More than 30 zones: the zone selector becomes a number field.
- Cost of publication on run time is not measured.

## Independent checks

| Check | State |
| --- | --- |
| `python3 -I 🐍️results-pmv-oracle.py` (ISO 7730 Annex D program written from the standard) | run: 11 of 11 rows of the validation table within 0.05 |
| `🐍️results-ledger-oracle.py` (SQLite) writes the ledger fixture's expected figures | run |
| `🐍️results-tariff-oracle.py` (SQLite) writes the tariff fixture's expected bill | run |
| CSV fixture written by Python's `csv` module | run |
| Chart axis fixture written by a Python recomputation | run |
| Comparison with the Rust code | PMV passed (coordinator); the others not run |
| Totals against EnergyPlus output | not done |

## Commands still to run, one at a time

`P` = `✏️s/🔌️plugins/🔋️energy/Cargo.toml`, `M` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.toml`, each as
`repo cargo --store=shared --configuration=prototype -- test --manifest-path <manifest> -p <crate> --jobs 4`:

1. `P`: `semio-s-plugin-energy-engine-comfort`, `-economics`, `-output`, `-results`, `-kernel`, `-sim`, `-sim-unit-tests`
2. root `Cargo.toml`: `semio-plugin-window-kits`
3. `M`: `semio-s-artifact-energy-model-editor-results`, `-session`, `-editor-edit`, `-editor`
4. TypeScript: `✏️editor/📊️results/🧪️tests` and `📮️publication/🧪️tests`

The new path dependencies change both energy `Cargo.lock` files.

## Files

- New: `E/🧾️results/📒️ledger/**`, `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/📈️chart/**`,
  `A/✏️editor/📊️results/📑️report/**`, `A/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/**`, test fixtures under
  `E/{💰️economics,📤️output,🛋️comfort}/🧪️tests/🧫️fixtures`, three `🐍️results-*-oracle.py` in this ticket.
- Changed in `E`: `🧾️results`, `💰️economics`, `📤️output`, `🛋️comfort` (source, tests, `Cargo.toml`);
  `🧪️sim/{🦀️.rs, 🔍️pipeline, 🧱️state, 🏃️run, 📮️packets, 🔚️close, 📡️wire/{🔎️census, 🔎️observation-and-decode,
  🛡️job-vocabulary-and-census}, 🧪️tests}`; `🌰️kernel/{⚙️config-and-state, 📋️timestep-job-types,
  🧭️zone-preparation, 🧾️coverage}`.
- Changed in `A`: `✏️editor/📊️results/{🦀️.rs, 🟦️.ts, 🔎️indexed, 📦️packages, 🧪️tests}`;
  `✏️editor/{🦀️.rs, 🎮️commands, 🖥️editor-impl, 🧮️reduce-and-helpers, 🎛️retained-commands,
  📚️examples-and-manifest, 📦️packages, 🧵️simulation-session/🔣️.json}`;
  `✏️editor/🎭️modes/✏️edit/{🦀️.rs, 📦️packages, 🛠️tools/⚡️simulation}`;
  `🧵️simulation-session/{🦀️.rs, 🧵️run-job, 📮️publication, 🧪️tests, 🧬️schema/⛽️publication}`.
- Removed with the meter table: `E/🧮️meters` (`Meter`, `MeterTable`, their tests), changed readers in
  `E/🏛️bestest`, `E/🧪️sim/{♻️restore, ♻️close, 🪜️retirement, 📡️wire}`, `🧪️tests/🧫️fixtures/🧮️numerical-laws`, and
  the `Cargo.toml` of meters, sim wire, sim retirement, session and editor results.
- Changed elsewhere: `🪟️window-kits/🦀️.rs` (module line).
