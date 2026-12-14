import{readFile,writeFile,mkdir}from"node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="house-paid-ground-cross-sampled-energy-fixture-delta",old="51220b1da6a0d0803b0c8003522a8b08f51f418ab710b51b31d1b59503d27ef6",live="df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e";
let path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs";let h=x=>createHash("sha256").update(x).digest("hex");if(h(await readFile(path))!==live)throw Error("live changed");
let s=await readFile(join(g,"house-ifc2x3-swept-placement-fixture-1216-delta","objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");function rep(a,b){if(s.split(a).length!==2)throw Error("anchor "+a);s=s.replace(a,b)}
rep("pub use original_structural_analysis::{OriginalIfcOpeningQuantityProof,OriginalNewWallIsolatedEnergySurface};","pub use original_structural_analysis::{OriginalIfcOpeningQuantityProof,OriginalNewWallIsolatedEnergySurface,OriginalNewWallSampledEnergySurface};");
rep("                                                                    let mut ground_space_quantities=[const { None };2];","                                                                    let mut ground_cross_energy=None;\n                                                                    let mut ground_space_quantities=[const { None };2];");
rep("                                                                        let outline=OriginalRoomOutline::Split(&ground_room);",`                                                                        let outline=OriginalRoomOutline::Split(&ground_room);
                                                                        if ordinal==3 {
                                                                            let mut cross_gross=basin_turns!(cx,OriginalCurvedRoomGrossMeasures::admit(outline,&read,revision,ordinal,cx));
                                                                            assert_eq!(basin_turns!(cx,cross_gross.as_mut().unwrap().step(outline,&read,ordinal,cx).map(|done|done.then_some(()))),Some(()));
                                                                            let mut cross_thermal=basin_turns!(cx,OriginalWallThermalStack::admit(&read,revision,12,cx));
                                                                            assert_eq!(basin_turns!(cx,cross_thermal.as_mut().unwrap().step(&read,12,cx).map(|done|done.then_some(()))),Some(()));
                                                                            let mut cross_absence=basin_turns!(cx,OriginalWallNoThermalOverride::admit(&read,revision,12,cx));
                                                                            assert_eq!(basin_turns!(cx,cross_absence.as_mut().unwrap().step(&read,12,cx).map(|done|done.then_some(()))),Some(()));
                                                                            ground_cross_energy=basin_turns!(cx,OriginalNewWallSampledEnergySurface::admit(&read,revision,ordinal,12,cx));
                                                                            assert!(ground_cross_energy.is_some());
                                                                            assert!((0..(1<<21)).any(|_|{
                                                                                let request=ground_cross_energy.as_ref().unwrap().requested();
                                                                                let frame=request.and_then(|index|opening_finish_frames.get(index)).and_then(Option::as_ref);
                                                                                caller.turn(one,|cx|{
                                                                                    basin_turn_budget(cx)?;
                                                                                    Ok(ground_cross_energy.as_mut().unwrap().step(&read,ordinal,12,outline,cross_gross.as_ref().unwrap(),&ground_cover,&shapes,cross_thermal.as_ref().unwrap(),cross_absence.as_ref().unwrap(),frame,cx))
                                                                                }).expect("ground cross energy turn").expect("ground cross energy")
                                                                            }));
                                                                            retire_sweep_states!(cross_gross,cross_thermal,cross_absence);
                                                                        }`);
rep("for (stage,id) in (5174..5177).enumerate(){assert_eq!(ground_bay_authoring.as_ref().unwrap().id_at(stage),Some(id));}",`for (stage,id) in (5174..5177).enumerate(){assert_eq!(ground_bay_authoring.as_ref().unwrap().id_at(stage),Some(id));}

let mut ground_cross_authoring=None;
let mut ground_cross_turn=|grant|caller.turn(grant,|cx|{
    basin_turn_budget(cx)?;
    Ok(held.original_mut().unwrap().new_wall_sampled_authoring_issued(
        &read,12,IfcWallDerivedPredecessor::Wall(ground_bay_authoring.as_ref().unwrap()),
        &wall_containment[12],ground_cross_energy.as_ref().unwrap(),&mut ground_cross_authoring,cx))
}).expect("ground cross authoring turn").expect("ground cross authoring");
assert_eq!(ground_cross_turn(denied),None);
assert_eq!((0..16384).find_map(|_|ground_cross_turn(one)),Some(5179));
assert_eq!(ground_cross_turn(one),Some(5179));
for (stage,id) in (5177..5180).enumerate(){assert_eq!(ground_cross_authoring.as_ref().unwrap().id_at(stage),Some(id));}`);
rep("retire_sweep_states!(ground_bay_authoring,ground_bay_energy,","retire_sweep_states!(ground_cross_authoring,ground_cross_energy,ground_bay_authoring,ground_bay_energy,");
let next=h(s),out=join(g,stage);await mkdir(join(out,"objects"),{recursive:true});await writeFile(join(out,"objects",next),s);let u=JSON.stringify([[path,live,old,next]]);await writeFile(join(out,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:h(u),old,live}));
