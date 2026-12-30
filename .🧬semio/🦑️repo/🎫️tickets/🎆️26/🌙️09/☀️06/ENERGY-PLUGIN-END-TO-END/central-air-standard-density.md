# Central-air standard density correction

The live resumable central-air kernel now uses one dry standard density at 20 °C, derived from the run model's site elevation: `101325 * (1 - 2.25577e-5 * elevation_m)^5.2559`, passed to the existing `props::moist_air_density(20, 0, pressure)` owner. The helper returns no density for nonfinite or nonphysical elevation/pressure. The timestep supplies this value separately from hourly weather pressure; the latter remains the coil psychrometric input. The three mounted conversions in `🌰️kernel/🌬️air-loop/🦀️.rs` now use that same density for central fan/coil mass flow, per-terminal supply, and zone-reset load calculation. Unrelated standalone air systems, infiltration and heat exchange were not changed.

The run's site is `model.site.elevation_m`: the kernel's solar and sky calculations already use `model.site`, and the retained simulation input copies the authored site into the run model. Weather file elevation remains separate metadata. This follows the documented [EnergyPlus 25.2 standard conditions](https://bigladdersoftware.com/epx/docs/25-2/input-output-reference/standard-energyplus-conditions.html); weather pressure does not define the nominal mass flow.

`standard-density.schema.json` and `standard-density.json` in the air-loop fixtures describe five site vectors, weather pressure variations, and three independently recorded EnergyPlus 25.2 results. The actual controlled EnergyPlus matrix ran in `20261229T173232957Z-70834-i736hm`: elevation 1829 m produced density 0.965081520140 kg/m³ at both 81198 and 84000 Pa design weather pressure; elevation 1550 m produced 0.998847218974 kg/m³. The native owned gas-property law gives 0.964912122945 and 0.998671895011 kg/m³, respectively. Their differences are 0.0001694 and 0.0001754 kg/m³, inside the specified 0.0003 kg/m³ tolerance; the constants differ. At 1829 m, the calculated 0.5 m³/s mass flow is 0.482456061473 kg/s against EnergyPlus's 0.482540760070 kg/s. The previously frozen release input remains unchanged.

The added Rust test reads the fixture and checks per-terminal mass, reset temperature, conductance, fan/coil heat balance and supply temperature across both weather pressures and two humidity ratios, plus invalid density/elevation. The 12 existing central-air fixture inputs explicitly retain their prior 1.2 kg/m³ to preserve their frozen arithmetic expectations, and the separate kernel unit fixture does the same. Those Rust tests have **not** run while the release compilation occupies capacity.

AJV validated the new fixture schema; an independent source-and-number check compared all five vectors and the three real EnergyPlus values and parsed five changed Rust files with `tree-sitter-rust`. Run `20261229T173628389Z-79893-h86isw` passed:

```sh
repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/central-air-density-oracle.ts'
```

That check does not execute or type-check Rust. When the held release permits, run the focused kernel air-loop tests and the normal release capture with this updated source; until then the production fix is source-complete but native execution remains unverified.

The site density is validated before allocating the retained per-terminal vector, so an invalid elevation cannot abandon an unpublished allocation.
