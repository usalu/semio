import{readFile,writeFile,mkdir}from"node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="house-paid-ground-override-skip-spine-fixture-delta",old="03fb5b30ba89027a4b406c87f359e1d8ae58b506d2d8189689c8f82ac669a224",live="df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e";
let path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs";let h=x=>createHash("sha256").update(x).digest("hex");if(h(await readFile(path))!==live)throw Error("live changed");
let s=await readFile(join(g,"house-paid-ground-north-sampled-energy-fixture-1231-delta","objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");function rep(a,b){if(s.split(a).length!==2)throw Error("anchor "+a);s=s.replace(a,b)}
rep("pub use original_structural_analysis::{OriginalIfcOpeningQuantityProof,OriginalNewWallIsolatedEnergySurface,OriginalNewWallSampledEnergySurface};","pub use original_structural_analysis::{OriginalIfcOpeningQuantityProof,OriginalNewWallIsolatedEnergySurface,OriginalNewWallSampledEnergySurface,OriginalAuthoredWallThermalOverride};");
rep("                                                                    let mut ground_cross_energy=None;","                                                                    let mut ground_spine_energy=None;\n                                                                    let mut ground_cross_energy=None;");
rep("                                                                            retire_sweep_states!(cross_gross,cross_thermal,cross_absence);",`                                                                            let mut spine_thermal=basin_turns!(cx,OriginalWallThermalStack::admit(&read,revision,17,cx));
                                                                            assert_eq!(basin_turns!(cx,spine_thermal.as_mut().unwrap().step(&read,17,cx).map(|done|done.then_some(()))),Some(()));
                                                                            let mut spine_absence=basin_turns!(cx,OriginalWallNoThermalOverride::admit(&read,revision,17,cx));
                                                                            assert_eq!(basin_turns!(cx,spine_absence.as_mut().unwrap().step(&read,17,cx).map(|done|done.then_some(()))),Some(()));
                                                                            ground_spine_energy=basin_turns!(cx,OriginalNewWallSampledEnergySurface::admit(&read,revision,ordinal,17,cx));
                                                                            assert!(ground_spine_energy.is_some());
                                                                            assert!((0..(1<<21)).any(|_|{
                                                                                let request=ground_spine_energy.as_ref().unwrap().requested();
                                                                                let frame=request.and_then(|index|opening_finish_frames.get(index)).and_then(Option::as_ref);
                                                                                caller.turn(one,|cx|{
                                                                                    basin_turn_budget(cx)?;
                                                                                    Ok(ground_spine_energy.as_mut().unwrap().step(&read,ordinal,17,outline,cross_gross.as_ref().unwrap(),&ground_cover,&shapes,spine_thermal.as_ref().unwrap(),spine_absence.as_ref().unwrap(),frame,cx))
                                                                                }).expect("ground spine energy turn").expect("ground spine energy")
                                                                            }));
                                                                            retire_sweep_states!(spine_thermal,spine_absence,cross_gross,cross_thermal,cross_absence);`);
rep("for (stage,id) in (5186..5189).enumerate(){assert_eq!(ground_north_authoring.as_ref().unwrap().id_at(stage),Some(id));}",`for (stage,id) in (5186..5189).enumerate(){assert_eq!(ground_north_authoring.as_ref().unwrap().id_at(stage),Some(id));}

use super::original_structural_analysis::OriginalAuthoredWallThermalOverride;
let mut south_override=basin_turns!(cx,OriginalAuthoredWallThermalOverride::admit(&read,revision,16,cx));
assert!(south_override.is_some());
assert_eq!(basin_turns!(cx,south_override.as_mut().unwrap().step(&read,16,cx).map(|done|done.then_some(()))),Some(()));
let mut south_skip=None;
let mut south_turn=|grant|caller.turn(grant,|cx|{
    basin_turn_budget(cx)?;
    Ok(held.original_mut().unwrap().wall_override_skip_issued(
        &read,16,ground_north_authoring.as_ref().unwrap(),&wall_containment[16],
        south_override.as_ref().unwrap(),&mut south_skip,cx))
}).expect("south override skip turn").expect("south override skip");
assert_eq!(south_turn(denied),None);
assert_eq!((0..16384).find_map(|_|south_turn(one)),Some(5188));
assert_eq!(south_turn(one),Some(5188));

let mut ground_spine_authoring=None;
let mut ground_spine_turn=|grant|caller.turn(grant,|cx|{
    basin_turn_budget(cx)?;
    Ok(held.original_mut().unwrap().new_wall_sampled_authoring_issued(
        &read,17,IfcWallDerivedPredecessor::Skip(south_skip.as_ref().unwrap()),
        &wall_containment[17],ground_spine_energy.as_ref().unwrap(),&mut ground_spine_authoring,cx))
}).expect("ground spine authoring turn").expect("ground spine authoring");
assert_eq!(ground_spine_turn(denied),None);
assert_eq!((0..16384).find_map(|_|ground_spine_turn(one)),Some(5191));
assert_eq!(ground_spine_turn(one),Some(5191));
for (stage,id) in (5189..5192).enumerate(){assert_eq!(ground_spine_authoring.as_ref().unwrap().id_at(stage),Some(id));}`);
rep("retire_sweep_states!(ground_north_authoring,ground_north_energy,","retire_sweep_states!(ground_spine_authoring,ground_spine_energy,south_skip,south_override,ground_north_authoring,ground_north_energy,");
let next=h(s),out=join(g,stage);await mkdir(join(out,"objects"),{recursive:true});await writeFile(join(out,"objects",next),s);let u=JSON.stringify([[path,live,old,next]]);await writeFile(join(out,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:h(u),old,live}));
