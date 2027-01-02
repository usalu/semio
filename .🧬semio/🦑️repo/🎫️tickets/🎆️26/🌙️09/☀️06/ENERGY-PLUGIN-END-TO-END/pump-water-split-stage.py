from pathlib import Path
import re
source=(Path(__file__).parent/"pump-water-bridge-stage.py").read_text()
pos=source.index("out=ticket/")
exec(source[:pos])
files[k][1]=files[k][1].replace("self.stage = TimestepStage::SecondaryServiceHotWater; return Ok(());","self.stage = TimestepStage::SecondaryServiceHotWater;\n            return Ok(());").replace("        Ok(()) }\n\n    pub(super) fn step_pv","        Ok(())\n    }\n\n    pub(super) fn step_pv")
files[types][1]=files[types][1].replace("Solar { entity: u32, error: crate::solar::ShadowError }, PlantFluid { entity: u32 },","Solar { entity: u32, error: crate::solar::ShadowError },\n    PlantFluid { entity: u32 },").replace("Self::Solar { .. } => \"solarGeometry\", Self::PlantFluid { .. } => \"plantFluid\",","Self::Solar { .. } => \"solarGeometry\",\n            Self::PlantFluid { .. } => \"plantFluid\",").replace("TimestepStage::SecondaryPlant=>if let Err(fault)=self.step_plant_bounded(model,pre,state){return TimestepStep{progress:RetainedCloneProgress{copied_items:1,..Default::default()},fault:Some(fault)}},","TimestepStage::SecondaryPlant => {\n                if let Err(fault) = self.step_plant_bounded(model, pre, state) {\n                    return TimestepStep { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() }, fault: Some(fault) };\n                }\n            },")
tests=files[ktest][0]
moved=""
for name in ("energy_balance_near_zero_for_steady_state","run_period_from_config","unfunded_nonthermal_timestep_does_not_advance_and_funded_step_reports_progress"):
 pattern=rf"#\[test\]\nfn {name}\(\) \{{.*?\n\}}\n\n"
 if name.startswith("unfunded_"):
  match=re.search(pattern,tests,flags=re.S)
  if match is None: raise ValueError(name)
  moved=match.group(0).replace("crate::model::","model::").replace("default_weather(0)","weather()")
 tests,count=re.subn(pattern,"",tests,count=1,flags=re.S)
 if count!=1: raise ValueError(name)
files[ktest][1]=tests
manifest=base/"🌰️kernel/📦️packages/🦀️rust/Cargo.toml"
get(manifest)
files[manifest][1]+="\n[[test]]\nname = \"plant-water\"\npath = \"../../🧪️tests/🏭️plant-water/🦀️.rs\"\n"
law=base/"🌰️kernel/🧪️tests/🏭️plant-water/🦀️.rs"
if law.exists(): raise ValueError("integration path exists")
files[law]=["",(ticket/"pump-water-split-law.rs").read_text()+"\n"+moved]
sim_test=base/"🧪️sim/🧪️tests/🔬️unit/🦀️.rs"
get(sim_test)
files[sim_test][1]+=(ticket/"pump-water-publication-law.rs").read_text()
tail=source[pos:].replace("pump-water-bridge","pump-water-split")
exec(tail)
