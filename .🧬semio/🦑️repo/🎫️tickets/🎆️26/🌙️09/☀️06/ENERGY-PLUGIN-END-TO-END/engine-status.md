# Engine status (energy-engine), handover

Read `fleet-coordination.md` first. Start no cargo while `.cache/energy-goal/no-cargo` exists. One run at a time, one job. From the repository root.

## State (12-24 05:30)

| Item | State |
| --- | --- |
| Libraries green | every engine library the editor needs, plus kernel, zone-hvac, sim and its parts (`check --lib`) |
| Engine tests | 17 crates, 159 tests: model 25, schedule 4, results 10, economics 3, output 7, comfort 7, sizing 4, coils 4, zone-hvac 3, zone-air 4, precompute 4, kernel 26, sim-retirement 0, sim-restore 6, sim-unit-tests 31, sim 5, bestest 16 |
| One timing failure | `energy_job_previews_checkpoints_and_commits_bounded_steps` (< 8 ms per step): 27 and 57 ms under parallel tests on a loaded machine, passed 3 of 3 alone. Threshold unchanged |
| Cause fixed in `🧪️sim` | with a 1-unit work budget the job charged the unit before the funded write (preview build, retirement, run loop), which then refused forever; each turn now pays once (`📮️packets`, `🏃️run`). Before: 23/31 in 65 min, after: 31 s |
| Test setups fixed | `p7c3` terminal step funded with 2 units; ideal loads test got a 10 m by 2 m floor; precompute retirement test runs inside `invoke_original` (dev dependency `semio-framework-value-control-contract`) |
| EPW extension | does not build: framework plugin `🗃️document` imports `STALL_WAIT_CREDIT_US`, which is defined nowhere (not ours; blocker `g1-m15-442`) |
| Not run | BESTEST (14 cases, needs the EPW extension), speed |
| HVAC | only step 1 (`ZoneEquipmentDesign`); everything else unmounted, runs report it as approximated or ignored |

## Next runs, in order

From the repository root, with `SEMIO_LANGUAGE=en`.

1. Once the framework exports `STALL_WAIT_CREDIT_US`: check the EPW extension, then BESTEST below.

```bash
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --lib --manifest-path '✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/Cargo.toml' --jobs 1
```

2. Every engine test crate by crate (15 minutes on a warm cache): `sh "$T/run-engine-tests.sh" "$PWD/.cache/energy-goal/all"`, `T` = this ticket folder.

## BESTEST and speed (not run; whole release build, expected time unknown)

```bash
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END"; SEMIO_LANGUAGE=en SEMIO_ENERGY_BESTEST_RESULTS="$T/🗑️generated/bestest" repo cargo --store=shared --configuration=release --parallelism=1 -- test --manifest-path '✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/Cargo.toml' -p semio-s-plugin-energy-epw --test bestest-energyplus --jobs 1 -- --nocapture --include-ignored && python3 -I "$T/🧪️compare-bestest.py" "$T/🗑️generated/bestest"
```

Record the table in `engine-validation.md`. EnergyPlus is not installed (not to be downloaded); 630, 650, 930, 950 have no reference, 960 is not implemented. Speed: take the per-case wall time of this run for 600 and 900, add a multi-zone model, then profile.

## Open risks

- `🧪️sim` close and retirement free the ledger without reporting `released_bytes` or respecting the release grant: heap-exact close tests may fail.
- `Cargo.lock` goes stale when others change framework manifests while a run queues (`cannot update the lock file`): refresh with `… -- update --workspace --offline --manifest-path <M>`; never restore an old copy while a refresh is possible. Another machine's replica replaced both energy locks once.
- `stale-binary-contract`: compare `git hash-object 🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json` with `b734e440`, tell energy-main, start no install.
- Builds take 30 minutes and more per run while BIM builds; framework changes invalidate the cache.
- Zone unit (`🌡️zone_hvac`): fan and outdoor air alone never runs, no load means no outdoor air, COP clamped to 0.5 (`hvac-zone-unit-rules.md`).

## Unmounted engine files (no `mod` line; never compiled)

Binding order: `mount-plan.md`, section "Engine steps" (X1 ledger rows 5, 7, 13 and water volume; then weather; then the one schema change; then X2 to X6). Test green results, kernel and sim before X1, and record BESTEST before and after it.

| Area | Where under `⚙️engine` | Notes |
| --- | --- | --- |
| Sizing and setpoint hours | `📏️sizing/🪧️basis`, `🧾️results/📒️ledger/{📐️sizing-basis,🎯️setpoint-band}` | `wave-a.md`; sizing values are estimates from `SizingConfig::default()` |
| Monthly surfaces | code in `ledger-layout-row13.md` | not a file yet |
| Water volume | `🧾️results/📒️ledger/🚰️water-volume` | `hvac-inputs-other.md` |
| Hot water | `🚿️shw/🔥️mixed-storage`, `🌰️kernel/🧾️coverage/🚿️shw` | `hvac-inputs-shw.md` |
| Plant | `🌰️kernel/💧️hydronic-plant` | `hvac-inputs-plant.md` |
| Air loops | `🌰️kernel/🌬️air-loop` | `hvac-inputs-air.md` |
| Airflow, refrigeration, water use, faults | paths in `hvac-inputs-other.md` (e.g. `💧️water/🚰️use`) | same note |

Model inputs for hot water, plant and air loops were deferred (scope decision: the native derive lacks support for 14 of 17 mutations); schema steps are in `hvac-schema-steps.md`. Python oracles ran for these features; no Rust test did.

## Cancel and repeat (code read only, nothing compiled)

- No leak from the unreported `released_bytes`: close drops the ledger and state, Rust frees them; only the accounting is missing.
- Slow close: the ladder freed hourly samples one per turn (3 series per zone x 8760 x 2, about 50 000 turns per zone per year, plus 3 history vectors). Both production paths call one close step per turn, so a cancelled or finished annual run can look hung and hold its memory. How often the host calls a close step was not measured.
- Fix applied, not yet compiled: `sim-close-turns.patch` clears the `f64` vectors in one rung each; test `a_year_of_samples_closes_in_turns_independent_of_its_length` (< 32 turns). Next, on energy-main's go: tests of sim, sim-retirement, sim-restore, sim-unit-tests, before the release component is built.
- Not fixed: a job dropped without close keeps one of 64 `ENERGY_ABANDONMENT_SLOTS` and its memory; no production code calls `recover_abandoned`. Both host paths do close, so this needs a host that drops a route.
