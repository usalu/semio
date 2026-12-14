import{readFile,writeFile,mkdir}from"node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="house-paid-ground-west-sampled-energy-fixture-1246-delta",old="e9775ac6a361349951c7813fb7bd2561cdd7b60091602b909d6524a83016909d",live="df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e";
let path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs";let h=x=>createHash("sha256").update(x).digest("hex");if(h(await readFile(path))!==live)throw Error("live changed");
let s=await readFile(join(g,"house-ifc2x3-swept-usage-attachment-fixture-1242-delta","objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");function rep(a,b){if(s.split(a).length!==2)throw Error("anchor "+a);s=s.replace(a,b)}
rep("                                                                    let mut ground_wc_energy=None;","                                                                    let mut ground_west_energy=None;\n                                                                    let mut ground_wc_energy=None;");
rep("                                                                            retire_sweep_states!(wc_gross,wc_thermal,wc_absence,wc_openings);",`                                                                            let mut ground_west_thermal=basin_turns!(cx,OriginalWallThermalStack::admit(&read,revision,19,cx));
                                                                            assert_eq!(basin_turns!(cx,ground_west_thermal.as_mut().unwrap().step(&read,19,cx).map(|done|done.then_some(()))),Some(()));
                                                                            let mut ground_west_absence=basin_turns!(cx,OriginalWallNoThermalOverride::admit(&read,revision,19,cx));
                                                                            assert_eq!(basin_turns!(cx,ground_west_absence.as_mut().unwrap().step(&read,19,cx).map(|done|done.then_some(()))),Some(()));
                                                                            ground_west_energy=basin_turns!(cx,OriginalNewWallSampledEnergySurface::admit(&read,revision,ordinal,19,cx));
                                                                            assert!(ground_west_energy.is_some());
                                                                            assert!((0..(1<<21)).any(|_|{
                                                                                let request=ground_west_energy.as_ref().unwrap().requested();
                                                                                let frame=request.and_then(|index|opening_finish_frames.get(index)).and_then(Option::as_ref);
                                                                                caller.turn(one,|cx|{
                                                                                    basin_turn_budget(cx)?;
                                                                                    Ok(ground_west_energy.as_mut().unwrap().step(&read,ordinal,19,outline,wc_gross.as_ref().unwrap(),&ground_cover,&shapes,ground_west_thermal.as_ref().unwrap(),ground_west_absence.as_ref().unwrap(),frame,cx))
                                                                                }).expect("ground west energy turn").expect("ground west energy")
                                                                            }));
                                                                            assert!(caller.turn(one,|cx|{basin_turn_budget(cx)?;Ok(ground_west_energy.as_ref().unwrap().view_step(&read,18,cx))}).expect("ground west wrong-wall turn").is_err());
                                                                            retire_sweep_states!(ground_west_thermal,ground_west_absence,wc_gross,wc_thermal,wc_absence,wc_openings);`);
rep("for (stage,id) in (5192..5196).enumerate(){assert_eq!(ground_wc_authoring.as_ref().unwrap().id_at(stage),Some(id));}",`for (stage,id) in (5192..5196).enumerate(){assert_eq!(ground_wc_authoring.as_ref().unwrap().id_at(stage),Some(id));}

let mut ground_west_authoring=None;
let mut ground_west_turn=|grant|caller.turn(grant,|cx|{
    basin_turn_budget(cx)?;
    Ok(held.original_mut().unwrap().new_wall_sampled_authoring_issued(
        &read,19,IfcWallDerivedPredecessor::Existing(ground_wc_authoring.as_ref().unwrap()),
        &wall_containment[19],ground_west_energy.as_ref().unwrap(),&mut ground_west_authoring,cx))
}).expect("ground west authoring turn").expect("ground west authoring");
assert_eq!(ground_west_turn(denied),None);
assert_eq!((0..16384).find_map(|_|ground_west_turn(one)),Some(5198));
assert_eq!(ground_west_turn(one),Some(5198));
for (stage,id) in (5196..5199).enumerate(){assert_eq!(ground_west_authoring.as_ref().unwrap().id_at(stage),Some(id));}`);
rep("retire_sweep_states!(ground_wc_authoring,ground_wc_energy,","retire_sweep_states!(ground_west_authoring,ground_west_energy,ground_wc_authoring,ground_wc_energy,");
let next=h(s),out=join(g,stage);await mkdir(join(out,"objects"),{recursive:true});await writeFile(join(out,"objects",next),s);let u=JSON.stringify([[path,live,old,next]]);await writeFile(join(out,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:h(u),old,live}));
