import{readFile,writeFile,mkdir}from"node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="house-paid-ground-north-sampled-energy-fixture-delta",old="11b973e14cbe403b8390fa45bc4486fb3fcf74c02ad5295b5c8f4bfc1ed64c22",live="df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e";
let path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs";let h=x=>createHash("sha256").update(x).digest("hex");if(h(await readFile(path))!==live)throw Error("live changed");
let s=await readFile(join(g,"house-paid-ground-east-sampled-energy-fixture-delta","objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");function rep(a,b){if(s.split(a).length!==2)throw Error("anchor "+a);s=s.replace(a,b)}
rep("                                                                    let mut ground_east_energy=[const { None };2];","                                                                    let mut ground_north_energy=None;\n                                                                    let mut ground_east_energy=[const { None };2];");
rep("                                                                        let mut opening_area=basin_turns!(cx,OriginalRoomOpeningArea::admit(outline,&cover,&read,revision,ordinal,cx));",`                                                                        if ordinal==7 {
                                                                            let mut north_thermal=basin_turns!(cx,OriginalWallThermalStack::admit(&read,revision,15,cx));
                                                                            assert_eq!(basin_turns!(cx,north_thermal.as_mut().unwrap().step(&read,15,cx).map(|done|done.then_some(()))),Some(()));
                                                                            let mut north_absence=basin_turns!(cx,OriginalWallNoThermalOverride::admit(&read,revision,15,cx));
                                                                            assert_eq!(basin_turns!(cx,north_absence.as_mut().unwrap().step(&read,15,cx).map(|done|done.then_some(()))),Some(()));
                                                                            ground_north_energy=basin_turns!(cx,OriginalNewWallSampledEnergySurface::admit(&read,revision,ordinal,15,cx));
                                                                            assert!(ground_north_energy.is_some());
                                                                            assert!((0..(1<<21)).any(|_|{
                                                                                let request=ground_north_energy.as_ref().unwrap().requested();
                                                                                let frame=request.and_then(|index|opening_finish_frames.get(index)).and_then(Option::as_ref);
                                                                                caller.turn(one,|cx|{
                                                                                    basin_turn_budget(cx)?;
                                                                                    Ok(ground_north_energy.as_mut().unwrap().step(&read,ordinal,15,outline,gross.as_ref().unwrap(),&cover,&shapes,north_thermal.as_ref().unwrap(),north_absence.as_ref().unwrap(),frame,cx))
                                                                                }).expect("ground north energy turn").expect("ground north energy")
                                                                            }));
                                                                            retire_sweep_states!(north_thermal,north_absence);
                                                                        }
                                                                        let mut opening_area=basin_turns!(cx,OriginalRoomOpeningArea::admit(outline,&cover,&read,revision,ordinal,cx));`);
rep("    last_ground_east_authoring=group;\n}\n\nretire_sweep_states!(zone_receipts);",`    last_ground_east_authoring=group;
}

let mut ground_north_authoring=None;
let mut ground_north_turn=|grant|caller.turn(grant,|cx|{
    basin_turn_budget(cx)?;
    Ok(held.original_mut().unwrap().new_wall_sampled_authoring_issued(
        &read,15,IfcWallDerivedPredecessor::Wall(last_ground_east_authoring.as_ref().unwrap()),
        &wall_containment[15],ground_north_energy.as_ref().unwrap(),&mut ground_north_authoring,cx))
}).expect("ground north authoring turn").expect("ground north authoring");
assert_eq!(ground_north_turn(denied),None);
assert_eq!((0..16384).find_map(|_|ground_north_turn(one)),Some(5188));
assert_eq!(ground_north_turn(one),Some(5188));
for (stage,id) in (5186..5189).enumerate(){assert_eq!(ground_north_authoring.as_ref().unwrap().id_at(stage),Some(id));}

retire_sweep_states!(zone_receipts);`);
rep("retire_sweep_states!(last_ground_east_authoring,ground_east_energy,","retire_sweep_states!(ground_north_authoring,ground_north_energy,last_ground_east_authoring,ground_east_energy,");
let next=h(s),out=join(g,stage);await mkdir(join(out,"objects"),{recursive:true});await writeFile(join(out,"objects",next),s);let u=JSON.stringify([[path,live,old,next]]);await writeFile(join(out,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:h(u),old,live}));
