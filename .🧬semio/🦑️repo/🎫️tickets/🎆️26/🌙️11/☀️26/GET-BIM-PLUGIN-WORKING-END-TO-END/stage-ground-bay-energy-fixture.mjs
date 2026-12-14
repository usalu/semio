import{readFile,writeFile,mkdir}from"node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="house-paid-ground-bay-isolated-energy-fixture-delta",old="29a3d20c1aa9d5500f751c2e8e06775bd0f28789917738913210e90e09b66cff",live="df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e";
let path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs";let h=x=>createHash("sha256").update(x).digest("hex");if(h(await readFile(path))!==live)throw Error("live changed");
let s=await readFile(join(g,"house-ifc2x3-swept-profile-fixture-1207-delta","objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");function rep(a,b){if(s.split(a).length!==2)throw Error("anchor "+a);s=s.replace(a,b)}
rep("pub use original_structural_analysis::OriginalIfcOpeningQuantityProof;","pub use original_structural_analysis::{OriginalIfcOpeningQuantityProof,OriginalNewWallIsolatedEnergySurface};");
rep("                                                                    let mut later_room_quantities=[const { None };7];","                                                                    let mut ground_bay_energy=None;\n                                                                    let mut later_room_quantities=[const { None };7];");
rep('                                                                        let mut opening_area=basin_turns!(cx,OriginalRoomOpeningArea::admit(outline,&cover,&read,revision,ordinal,cx));',`                                                                        if ordinal==6 {
                                                                            let mut bay_new_thermal=basin_turns!(cx,OriginalWallThermalStack::admit(&read,revision,11,cx));
                                                                            assert_eq!(basin_turns!(cx,bay_new_thermal.as_mut().unwrap().step(&read,11,cx).map(|done|done.then_some(()))),Some(()));
                                                                            let mut bay_new_absence=basin_turns!(cx,OriginalWallNoThermalOverride::admit(&read,revision,11,cx));
                                                                            assert_eq!(basin_turns!(cx,bay_new_absence.as_mut().unwrap().step(&read,11,cx).map(|done|done.then_some(()))),Some(()));
                                                                            ground_bay_energy=basin_turns!(cx,OriginalNewWallIsolatedEnergySurface::admit(&read,revision,ordinal,11,cx));
                                                                            assert!(ground_bay_energy.is_some());
                                                                            assert!((0..(1<<21)).any(|_|{
                                                                                let request=ground_bay_energy.as_ref().unwrap().requested();
                                                                                let frame=request.and_then(|index|opening_finish_frames.get(index)).and_then(Option::as_ref);
                                                                                caller.turn(one,|cx|{
                                                                                    basin_turn_budget(cx)?;
                                                                                    Ok(ground_bay_energy.as_mut().unwrap().step(&read,ordinal,11,outline,gross.as_ref().unwrap(),&cover,&shapes,bay_new_thermal.as_ref().unwrap(),bay_new_absence.as_ref().unwrap(),frame,cx))
                                                                                }).expect("ground bay energy turn").expect("ground bay energy")
                                                                            }));
                                                                            retire_sweep_states!(bay_new_thermal,bay_new_absence);
                                                                        }
                                                                        let mut opening_area=basin_turns!(cx,OriginalRoomOpeningArea::admit(outline,&cover,&read,revision,ordinal,cx));`);
rep("for (stage,id) in (5170..5174).enumerate(){assert_eq!(west_wall_authoring.as_ref().unwrap().id_at(stage),Some(id));}",`for (stage,id) in (5170..5174).enumerate(){assert_eq!(west_wall_authoring.as_ref().unwrap().id_at(stage),Some(id));}

let mut ground_bay_authoring=None;
let mut ground_bay_turn=|grant|caller.turn(grant,|cx|{
    basin_turn_budget(cx)?;
    Ok(held.original_mut().unwrap().new_wall_isolated_authoring_issued(
        &read,11,IfcWallDerivedPredecessor::Existing(west_wall_authoring.as_ref().unwrap()),
        &wall_containment[11],ground_bay_energy.as_ref().unwrap(),&mut ground_bay_authoring,cx))
}).expect("ground bay authoring turn").expect("ground bay authoring");
assert_eq!(ground_bay_turn(denied),None);
assert_eq!((0..16384).find_map(|_|ground_bay_turn(one)),Some(5176));
assert_eq!(ground_bay_turn(one),Some(5176));
for (stage,id) in (5174..5177).enumerate(){assert_eq!(ground_bay_authoring.as_ref().unwrap().id_at(stage),Some(id));}`);
rep("retire_sweep_states!(west_wall_authoring,west_energy,west_phase,","retire_sweep_states!(ground_bay_authoring,ground_bay_energy,west_wall_authoring,west_energy,west_phase,");
let next=h(s),out=join(g,stage);await mkdir(join(out,"objects"),{recursive:true});await writeFile(join(out,"objects",next),s);let u=JSON.stringify([[path,live,old,next]]);await writeFile(join(out,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:h(u),old,live}));
