import{readFile,writeFile,mkdir}from"node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="house-paid-upper-bedroom-sampled-energy-fixture-delta",old="4cbcf80bd505a9156fd740605e56dc519ac67bb2fb78d6999b1bee6969349c33",live="df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e";
let path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs";let h=x=>createHash("sha256").update(x).digest("hex");if(h(await readFile(path))!==live)throw Error("live changed");
let s=await readFile(join(g,"house-paid-upper-bay-isolated-energy-fixture-1256-delta","objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");function rep(a,b){if(s.split(a).length!==2)throw Error("anchor "+a);s=s.replace(a,b)}
rep("                                                                    let mut upper_bay_energy=None;","                                                                    let mut upper_bedroom_energy=None;\n                                                                    let mut upper_bay_energy=None;");
rep("                                                                            retire_sweep_states!(upper_bay_thermal,upper_bay_absence);",`                                                                            let mut bedroom_thermal=basin_turns!(cx,OriginalWallThermalStack::admit(&read,revision,23,cx));
                                                                            assert_eq!(basin_turns!(cx,bedroom_thermal.as_mut().unwrap().step(&read,23,cx).map(|done|done.then_some(()))),Some(()));
                                                                            let mut bedroom_absence=basin_turns!(cx,OriginalWallNoThermalOverride::admit(&read,revision,23,cx));
                                                                            assert_eq!(basin_turns!(cx,bedroom_absence.as_mut().unwrap().step(&read,23,cx).map(|done|done.then_some(()))),Some(()));
                                                                            upper_bedroom_energy=basin_turns!(cx,OriginalNewWallSampledEnergySurface::admit(&read,revision,ordinal,23,cx));
                                                                            assert!(upper_bedroom_energy.is_some());
                                                                            assert!((0..(1<<21)).any(|_|{
                                                                                let request=upper_bedroom_energy.as_ref().unwrap().requested();
                                                                                let frame=request.and_then(|index|opening_finish_frames.get(index)).and_then(Option::as_ref);
                                                                                caller.turn(one,|cx|{
                                                                                    basin_turn_budget(cx)?;
                                                                                    Ok(upper_bedroom_energy.as_mut().unwrap().step(&read,ordinal,23,outline,gross.as_ref().unwrap(),&cover,&shapes,bedroom_thermal.as_ref().unwrap(),bedroom_absence.as_ref().unwrap(),frame,cx))
                                                                                }).expect("upper bedroom energy turn").expect("upper bedroom energy")
                                                                            }));
                                                                            retire_sweep_states!(bedroom_thermal,bedroom_absence,upper_bay_thermal,upper_bay_absence);`);
rep("for (stage,id) in (5205..5208).enumerate(){assert_eq!(upper_bay_authoring.as_ref().unwrap().id_at(stage),Some(id));}",`for (stage,id) in (5205..5208).enumerate(){assert_eq!(upper_bay_authoring.as_ref().unwrap().id_at(stage),Some(id));}

let mut upper_bedroom_authoring=None;
let mut upper_bedroom_turn=|grant|caller.turn(grant,|cx|{
    basin_turn_budget(cx)?;
    Ok(held.original_mut().unwrap().new_wall_sampled_authoring_issued(
        &read,23,IfcWallDerivedPredecessor::Wall(upper_bay_authoring.as_ref().unwrap()),
        &wall_containment[23],upper_bedroom_energy.as_ref().unwrap(),&mut upper_bedroom_authoring,cx))
}).expect("upper bedroom authoring turn").expect("upper bedroom authoring");
assert_eq!(upper_bedroom_turn(denied),None);
assert_eq!((0..16384).find_map(|_|upper_bedroom_turn(one)),Some(5210));
assert_eq!(upper_bedroom_turn(one),Some(5210));
for (stage,id) in (5208..5211).enumerate(){assert_eq!(upper_bedroom_authoring.as_ref().unwrap().id_at(stage),Some(id));}`);
rep("retire_sweep_states!(upper_bay_authoring,upper_bay_energy,","retire_sweep_states!(upper_bedroom_authoring,upper_bedroom_energy,upper_bay_authoring,upper_bay_energy,");
let next=h(s),out=join(g,stage);await mkdir(join(out,"objects"),{recursive:true});await writeFile(join(out,"objects",next),s);let u=JSON.stringify([[path,live,old,next]]);await writeFile(join(out,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:h(u),old,live}));
