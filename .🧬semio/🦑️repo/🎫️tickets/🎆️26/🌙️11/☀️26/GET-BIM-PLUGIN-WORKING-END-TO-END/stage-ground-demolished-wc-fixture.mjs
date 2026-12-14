import{readFile,writeFile,mkdir}from"node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="house-paid-ground-demolished-wc-fixture-delta",old="31700a239a9a3d735b7954701d8d7a99dafa4d30c9d5dec04af570167f3f8632",live="df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e";
let path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs";let h=x=>createHash("sha256").update(x).digest("hex");if(h(await readFile(path))!==live)throw Error("live changed");
let s=await readFile(join(g,"house-paid-ground-override-skip-spine-fixture-delta","objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");function rep(a,b){if(s.split(a).length!==2)throw Error("anchor "+a);s=s.replace(a,b)}
rep("                                                                    let mut ground_spine_energy=None;","                                                                    let mut ground_wc_energy=None;\n                                                                    let mut ground_wc_phase=None;\n                                                                    let mut ground_spine_energy=None;");
rep("                                                                        let mut ground_opening_area=basin_turns!(cx,OriginalRoomOpeningArea::admit(outline,&ground_cover,&read,revision,ordinal,cx));",`                                                                        if ordinal==4 {
                                                                            let mut wc_gross=basin_turns!(cx,OriginalCurvedRoomGrossMeasures::admit(outline,&read,revision,ordinal,cx));
                                                                            assert_eq!(basin_turns!(cx,wc_gross.as_mut().unwrap().step(outline,&read,ordinal,cx).map(|done|done.then_some(()))),Some(()));
                                                                            ground_wc_phase=basin_turns!(cx,OriginalWallAuthoredPhase::capture(&read,revision,18,cx));
                                                                            assert_eq!(basin_turns!(cx,ground_wc_phase.as_ref().unwrap().view_step(&read,18,cx)),Some("Demolished"));
                                                                            let mut wc_thermal=basin_turns!(cx,OriginalWallThermalStack::admit(&read,revision,18,cx));
                                                                            assert_eq!(basin_turns!(cx,wc_thermal.as_mut().unwrap().step(&read,18,cx).map(|done|done.then_some(()))),Some(()));
                                                                            let mut wc_absence=basin_turns!(cx,OriginalWallNoThermalOverride::admit(&read,revision,18,cx));
                                                                            assert_eq!(basin_turns!(cx,wc_absence.as_mut().unwrap().step(&read,18,cx).map(|done|done.then_some(()))),Some(()));
                                                                            let mut wc_openings=basin_turns!(cx,OriginalWallNoHostedOpenings::admit(&read,revision,18,cx));
                                                                            assert_eq!(basin_turns!(cx,wc_openings.as_mut().unwrap().step(&read,18,cx).map(|done|done.then_some(()))),Some(()));
                                                                            ground_wc_energy=basin_turns!(cx,OriginalCurvedWallEnergySurface::admit(&read,revision,ordinal,18,cx));
                                                                            assert!(ground_wc_energy.is_some());
                                                                            assert_eq!(curved_turns!(cx,ground_wc_energy.as_mut().unwrap().step(&read,ordinal,18,outline,wc_gross.as_ref().unwrap(),&ground_cover,&shapes,ground_wc_phase.as_ref().unwrap(),wc_thermal.as_ref().unwrap(),wc_absence.as_ref().unwrap(),OriginalWallOpeningsProof::Empty(wc_openings.as_ref().unwrap()),cx).map(|done|done.then_some(()))),Some(()));
                                                                            retire_sweep_states!(wc_gross,wc_thermal,wc_absence,wc_openings);
                                                                        }
                                                                        let mut ground_opening_area=basin_turns!(cx,OriginalRoomOpeningArea::admit(outline,&ground_cover,&read,revision,ordinal,cx));`);
rep("for (stage,id) in (5189..5192).enumerate(){assert_eq!(ground_spine_authoring.as_ref().unwrap().id_at(stage),Some(id));}",`for (stage,id) in (5189..5192).enumerate(){assert_eq!(ground_spine_authoring.as_ref().unwrap().id_at(stage),Some(id));}

let mut ground_wc_authoring=None;
let mut ground_wc_turn=|grant|caller.turn(grant,|cx|{
    basin_turn_budget(cx)?;
    Ok(held.original_mut().unwrap().existing_wall_authoring_issued(
        &read,4,18,IfcExistingWallAuthoringPredecessor::Derived(ground_spine_authoring.as_ref().unwrap()),
        &wall_containment[18],ground_wc_phase.as_ref().unwrap(),ground_wc_energy.as_ref().unwrap(),&mut ground_wc_authoring,cx))
}).expect("ground WC authoring turn").expect("ground WC authoring");
assert_eq!(ground_wc_turn(denied),None);
assert_eq!((0..16384).find_map(|_|ground_wc_turn(one)),Some(5195));
assert_eq!(ground_wc_turn(one),Some(5195));
for (stage,id) in (5192..5196).enumerate(){assert_eq!(ground_wc_authoring.as_ref().unwrap().id_at(stage),Some(id));}`);
rep("retire_sweep_states!(ground_spine_authoring,ground_spine_energy,","retire_sweep_states!(ground_wc_authoring,ground_wc_energy,ground_wc_phase,ground_spine_authoring,ground_spine_energy,");
let next=h(s),out=join(g,stage);await mkdir(join(out,"objects"),{recursive:true});await writeFile(join(out,"objects",next),s);let u=JSON.stringify([[path,live,old,next]]);await writeFile(join(out,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:h(u),old,live}));
