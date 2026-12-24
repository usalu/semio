# Engine validation, speed and test health

Status 2026-12-23: **no test has been run.** A first compile check (run by the coordinator) passed the `model`, `precompute` and `sim-unit-tests` test builds and one more, and failed `sim-restore`; its five errors are repaired but not yet compiled. No comparison table and no speed measurement exists yet.

## Changed, awaiting a build

- Five test builds: `EntityId` and `ScheduleId` receiving tests assert `read_copy_bytes` (fixture `copyBytes: 4` replaces `wrapperWork`); precompute retirement drives `begin_granted`/`step_granted` through an `AuthoringWallet` effect; restore and sim-unit tests drive `InteractiveJob::step` through `OriginalEnergyCaller::step_job` (real return claim and receiving place).
- Testing caller: a whole-year run gets `run_stock()` (64 GiB finite copy stock) and 32 numerical steps per turn.
- BESTEST check: `bestest-energyplus` test of the EPW extension (all 14 bundled cases, production EPW reader, optimized builds only), tolerances in `🏛️bestest/🧪️tests/🧫️fixtures/acceptance.json`, second implementation `🧪️compare-bestest.py`. The ignored comparison in `bestest-catalog` is removed.
- Invalid models: `ModelRule`/`ModelRefusal` in the model crate, shared by `Model::validate` and the job's first stage; 23 localized `modelRefused` run reasons; fixture `🔋️model/🧪️tests/🧫️fixtures/refusals.json`.

## Commands, one at a time, from the repository root

```
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🔋️energy/Cargo.toml' -p semio-s-plugin-energy-engine-sim-restore --jobs 4
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🔋️energy/Cargo.toml' -p semio-s-plugin-energy-engine-schedule --jobs 4
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🔋️energy/Cargo.toml' -p semio-s-plugin-energy-engine-model --jobs 4
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🔋️energy/Cargo.toml' -p semio-s-plugin-energy-engine-sim-unit-tests --jobs 4
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🔋️energy/Cargo.toml' -p semio-s-plugin-energy-engine-precompute --jobs 4
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🔋️energy/Cargo.toml' -p semio-s-plugin-energy-engine-sim --jobs 4
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🔋️energy/Cargo.toml' -p semio-s-plugin-energy-engine-bestest --jobs 4
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/Cargo.toml' -p semio-s-plugin-energy-epw --jobs 4
repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.toml' -p semio-s-artifact-energy-model --lib --jobs 4
SEMIO_ENERGY_BESTEST_RESULTS="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/🗑️generated/bestest" repo cargo --store=shared --configuration=release -- test --manifest-path '✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/Cargo.toml' -p semio-s-plugin-energy-epw --test bestest-energyplus --jobs 4 -- --nocapture --include-ignored
python3 '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/🧪️compare-bestest.py' '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/🗑️generated/bestest'
```

Then the speed profile of 600, 900 and a multi-zone model.

## Not verified

- EnergyPlus is not installed on this Mac. The committed `🔮️energyplus.json` files cover 10 cases and were built from the ASHRAE 140 description, not translated from `🔋️model.json`. 630, 650, 930 and 950 have no reference; 960 is not implemented.
- A fresh run needs the pinned download `OpenStudio-3.11.0+241b8abb4d-Darwin-arm64.tar.gz` (329 MB, from `github.com/NREL/OpenStudio/releases`, sha256 checked by the oracle setup). It needs the user's permission and was not done.
