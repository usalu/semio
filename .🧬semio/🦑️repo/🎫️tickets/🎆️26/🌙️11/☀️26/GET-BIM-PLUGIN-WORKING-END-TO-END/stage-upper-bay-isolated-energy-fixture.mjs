import{readFile,writeFile,mkdir}from"node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="house-paid-upper-bay-isolated-energy-fixture-delta",old="6064fb105117849011527f605868101fc24da11b7e07a2ecc0df5d90a9de715b",live="df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e";
let path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs";let h=x=>createHash("sha256").update(x).digest("hex");if(h(await readFile(path))!==live)throw Error("live changed");
let s=await readFile(join(g,"house-paid-upper-bath-sampled-energy-fixture-1255-delta","objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");function rep(a,b){if(s.split(a).length!==2)throw Error("anchor "+a);s=s.replace(a,b)}
rep("                                                                    let mut upper_bath_energy=[const { None };2];","                                                                    let mut upper_bay_energy=None;\n                                                                    let mut upper_bath_energy=[const { None };2];");
rep("                                                                        let mut opening_area=basin_turns!(cx,OriginalRoomOpeningArea::admit(outline,&cover,&read,revision,ordinal,cx));",`                                                                        if ordinal==10 {
                                                                            let mut upper_bay_thermal=basin_turns!(cx,OriginalWallThermalStack::admit(&read,revision,22,cx));
                                                                            assert_eq!(basin_turns!(cx,upper_bay_thermal.as_mut().unwrap().step(&read,22,cx).map(|done|done.then_some(()))),Some(()));
                                                                            let mut upper_bay_absence=basin_turns!(cx,OriginalWallNoThermalOverride::admit(&read,revision,22,cx));
                                                                            assert_eq!(basin_turns!(cx,upper_bay_absence.as_mut().unwrap().step(&read,22,cx).map(|done|done.then_some(()))),Some(()));
                                                                            upper_bay_energy=basin_turns!(cx,OriginalNewWallIsolatedEnergySurface::admit(&read,revision,ordinal,22,cx));
                                                                            assert!(upper_bay_energy.is_some());
                                                                            assert!((0..(1<<21)).any(|_|{
                                                                                let request=upper_bay_energy.as_ref().unwrap().requested();
                                                                                let frame=request.and_then(|index|opening_finish_frames.get(index)).and_then(Option::as_ref);
                                                                                caller.turn(one,|cx|{
                                                                                    basin_turn_budget(cx)?;
                                                                                    Ok(upper_bay_energy.as_mut().unwrap().step(&read,ordinal,22,outline,gross.as_ref().unwrap(),&cover,&shapes,upper_bay_thermal.as_ref().unwrap(),upper_bay_absence.as_ref().unwrap(),frame,cx))
                                                                                }).expect("upper bay energy turn").expect("upper bay energy")
                                                                            }));
                                                                            retire_sweep_states!(upper_bay_thermal,upper_bay_absence);
                                                                        }
                                                                        let mut opening_area=basin_turns!(cx,OriginalRoomOpeningArea::admit(outline,&cover,&read,revision,ordinal,cx));`);
rep("    last_upper_bath_authoring=group;\n}\n\nretire_sweep_states!(zone_receipts);",`    last_upper_bath_authoring=group;
}

let mut upper_bay_authoring=None;
let mut upper_bay_turn=|grant|caller.turn(grant,|cx|{
    basin_turn_budget(cx)?;
    Ok(held.original_mut().unwrap().new_wall_isolated_authoring_issued(
        &read,22,IfcWallDerivedPredecessor::Wall(last_upper_bath_authoring.as_ref().unwrap()),
        &wall_containment[22],upper_bay_energy.as_ref().unwrap(),&mut upper_bay_authoring,cx))
}).expect("upper bay authoring turn").expect("upper bay authoring");
assert_eq!(upper_bay_turn(denied),None);
assert_eq!((0..16384).find_map(|_|upper_bay_turn(one)),Some(5207));
assert_eq!(upper_bay_turn(one),Some(5207));
for (stage,id) in (5205..5208).enumerate(){assert_eq!(upper_bay_authoring.as_ref().unwrap().id_at(stage),Some(id));}

retire_sweep_states!(zone_receipts);`);
rep("retire_sweep_states!(last_upper_bath_authoring,upper_bath_energy,","retire_sweep_states!(upper_bay_authoring,upper_bay_energy,last_upper_bath_authoring,upper_bath_energy,");
let next=h(s),out=join(g,stage);await mkdir(join(out,"objects"),{recursive:true});await writeFile(join(out,"objects",next),s);let u=JSON.stringify([[path,live,old,next]]);await writeFile(join(out,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:h(u),old,live}));
