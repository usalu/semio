# Pinned EnergyPlus wall-basis oracle readiness

No EnergyPlus process was started for this test. The repo capacity sample reported -1,613 MB headroom, nine running grants, nine waiting requests and the disk hard guard; a full simulator cannot currently obtain capacity without competing with active work. No admission was bypassed.

The prepared two-case input uses the exact previously executed one-day neutral cube with SHA-256 `65ef6da21f7d75b0f92e922c5efe6ece794f34269d3d201fefdfc9bf7f120b96`, the previously held Denver EPW SHA-256 `1d0402144460a26265555a18a9cdfe4f0f7d9b4f57d6194847af7959b518571f`, and the ticket-local EnergyPlus 25.2.0 runtime. The cube's earlier EnergyPlus execution is recorded in [ventilation-runtime-oracle.md](ventilation-runtime-oracle.md); the new infiltration variants have **not** been executed.

`wall-energyplus-prepare.ts` reads that exact prior input, extracts each polygon's gross area using Three.js triangles, adds a single infiltration record and the official standard-density hourly output variable, and writes only to `🗑️generated/wall-oracle/`. Each of the six outdoor cube faces is 9 m²: four walls total 36 m², and all outdoor faces including roof and floor total 54 m². Decimal.js independently multiplies the shared 0.00018 m³/s/m² rate to give 0.00648 and 0.00972 m³/s when the existing schedule is on. The two prepared documents are identical except for their calculation method (run 20270101T095609347Z-59471-3nw4z0).

| Input | SHA-256 | Expected design flow |
| --- | --- | ---: |
| `wall.epJSON` | `96187cdeeab95b5c248c43d8f2328c00ec116e202f4df06c5b470b36b2f4998d` | 0.00648 m³/s |
| `all.epJSON` | `78dc1344e0f4298ad1d61bf164349557a2f0895120dd84f83cab5d3aca1647bf` | 0.00972 m³/s |

Geometry and input generation ran as 20270101T095527258Z-58609-g1p53l. AJV accepted both modified object groups against the bundled EnergyPlus schema (run 20270101T095539918Z-58883-u61uro; the schema's custom `singleLine` format was ignored). This is an independent extracted-geometry and schema check, not an EnergyPlus result or an actual BEM comparison.

Once repo capacity admits the simulator, the exact capacity-bound command from the workspace root is:

```sh
repo tools exec python -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/wall-energyplus-run.py'
```

Do not add `--light`. The ticket-local runner checks the actual 25.2.0 version, both input hashes and EPW hash, runs both cases into unique directories under `🗑️generated/wall-oracle/`, and requires 24 aligned schedule and standard-density airflow observations against the two expected bases. Its Python syntax and actual version-expression checks passed in 20270101T095629334Z-59915-fdj47k. The runner and its SQL expectations have not been exercised for these new inputs.

Relevant official contracts: [EnergyPlus 25.2 infiltration method and standard density](https://bigladdersoftware.com/epx/docs/25-2/input-output-reference/group-airflow.html), [gross exterior wall area source](https://github.com/NatLabRockies/EnergyPlus/blob/v25.2.0/src/EnergyPlus/SurfaceGeometry.cc#L387), [wall-flow design calculation](https://github.com/NatLabRockies/EnergyPlus/blob/v25.2.0/src/EnergyPlus/HeatBalanceAirManager.cc#L768).

At 10:55 UTC the exact recommended command entered the normal repo tool capacity queue in session 14791 and run 20270101T105543609Z-34822-qtqziz. At the 10:57 UTC poll it still lacked enough host memory to start its command. The simulator has produced no wall-only or all-exterior outputs yet.
