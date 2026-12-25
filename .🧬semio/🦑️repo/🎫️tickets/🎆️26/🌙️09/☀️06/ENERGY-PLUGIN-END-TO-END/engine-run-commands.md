# Engine commands, one job each

From the repository root. Start none while `.cache/energy-goal/no-cargo` exists. `T` = this ticket folder.

| Order | What | Command |
| --- | --- | --- |
| 1 | five key crates | `check … --lib -p semio-s-plugin-energy-engine-{num,envelope,fenestration,precompute,scene}` (log `.cache/energy-goal/batches/five.log`) |
| 2 | remaining libraries | `python3 -I "$T/check-engine-batches.py" "$PWD/.cache/energy-goal/batches" --size 15 --from 10 --first-crates results,kernel,zone-hvac,sim-retirement,sim-wire,sizing,sim` |
| 3 | tests | `sh "$T/run-engine-tests.sh" "$PWD/.cache/energy-goal/tests"` (JOBS defaults to 1) |
| 4 | BESTEST, 14 cases, release | command A |
| 5 | comparison table | `python3 -I "$T/🧪️compare-bestest.py" "$T/🗑️generated/bestest"` |

Command A:

```bash
SEMIO_LANGUAGE=en SEMIO_ENERGY_BESTEST_RESULTS="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/🗑️generated/bestest" repo cargo --store=shared --configuration=release --parallelism=1 -- test --manifest-path '✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/Cargo.toml' -p semio-s-plugin-energy-epw --test bestest-energyplus --jobs 1 -- --nocapture --include-ignored
```

## Must pass before the ledger change (step X1 of `mount-plan.md`) is mounted

Tests of `results`, `economics`, `output`, `sizing`, `precompute`, `kernel`, `sim-retirement`, `sim-restore`, `sim-unit-tests`, `sim`. A failure that exists before the mount is fixed first, so that the mount's own failures are readable. `bestest` and the BESTEST table are recorded before the mount and repeated after it (the loads must not change).

## Speed

Annual 600, 900 and a multi-zone model in release, run time taken from the BESTEST run per case; profile only after the table is recorded.

## After the BIM pause (energy-main, order; one run at a time, one job)

1. `check --keep-going --lib -p` `…-kernel -p …-zone-hvac -p …-sim -p …-sim-retirement -p …-sim-wire -p …-sim-restore`; fix all errors as one batch.
2. `test --no-fail-fast -p` results, kernel, zone-hvac, comfort, economics, sim-unit-tests in one run (split if the request is far above 1.1 GB).
3. Then only what energy-editor's 17 blocked crates need: bestest coils controls curves daylight economics electrical fans gains heat-recovery ideal-hvac meters metrics output plant site sizing zone-air (`check --lib`; epw lives in `🧩️extensions/🌦️epw/Cargo.toml`, `-p semio-s-plugin-energy-epw`). Tell energy-editor when green.
