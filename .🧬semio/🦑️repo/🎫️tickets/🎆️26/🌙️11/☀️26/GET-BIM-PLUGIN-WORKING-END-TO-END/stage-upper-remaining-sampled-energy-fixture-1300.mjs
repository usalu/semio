import{readFile,writeFile,mkdir}from"node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="house-paid-upper-remaining-sampled-energy-fixture-1300-delta",old="6c29b5c62289e803b3fe8e1cd9f01a14d9d962b2867923e158cd4e53d78de0b9",live="df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e";
let path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs";let h=x=>createHash("sha256").update(x).digest("hex");if(h(await readFile(path))!==live)throw Error("live changed");
let s=await readFile(join(g,"house-ifc2x3-fourth-wall-frontier-1256-rebased-delta","objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");function rep(a,b){if(s.split(a).length!==2)throw Error("anchor "+a);s=s.replace(a,b)}
rep("                                                                    let mut upper_bedroom_energy=None;","                                                                    let mut upper_remaining_energy=[const { None };6];\n                                                                    let mut upper_bedroom_energy=None;");
rep("                                                                        let mut opening_area=basin_turns!(cx,OriginalRoomOpeningArea::admit(outline,&cover,&read,revision,ordinal,cx));",`                                                                        let selected_upper:&[(usize,usize)]=match ordinal{
                                                                            8=>&[(3,27)],9=>&[(5,29)],10=>&[(0,24),(4,28)],11=>&[(1,25),(2,26)],_=>&[],
                                                                        };
                                                                        for &(slot,wall_ordinal) in selected_upper {
                                                                            let mut upper_thermal=basin_turns!(cx,OriginalWallThermalStack::admit(&read,revision,wall_ordinal,cx));
                                                                            assert_eq!(basin_turns!(cx,upper_thermal.as_mut().unwrap().step(&read,wall_ordinal,cx).map(|done|done.then_some(()))),Some(()));
                                                                            let mut upper_absence=basin_turns!(cx,OriginalWallNoThermalOverride::admit(&read,revision,wall_ordinal,cx));
                                                                            assert_eq!(basin_turns!(cx,upper_absence.as_mut().unwrap().step(&read,wall_ordinal,cx).map(|done|done.then_some(()))),Some(()));
                                                                            upper_remaining_energy[slot]=basin_turns!(cx,OriginalNewWallSampledEnergySurface::admit(&read,revision,ordinal,wall_ordinal,cx));
                                                                            assert!(upper_remaining_energy[slot].is_some());
                                                                            assert!((0..(1<<21)).any(|_|{
                                                                                let request=upper_remaining_energy[slot].as_ref().unwrap().requested();
                                                                                let frame=request.and_then(|index|opening_finish_frames.get(index)).and_then(Option::as_ref);
                                                                                caller.turn(one,|cx|{
                                                                                    basin_turn_budget(cx)?;
                                                                                    Ok(upper_remaining_energy[slot].as_mut().unwrap().step(&read,ordinal,wall_ordinal,outline,gross.as_ref().unwrap(),&cover,&shapes,upper_thermal.as_ref().unwrap(),upper_absence.as_ref().unwrap(),frame,cx))
                                                                                }).expect("upper wall energy turn").expect("upper wall energy")
                                                                            }));
                                                                            retire_sweep_states!(upper_thermal,upper_absence);
                                                                        }
                                                                        let mut opening_area=basin_turns!(cx,OriginalRoomOpeningArea::admit(outline,&cover,&read,revision,ordinal,cx));`);
rep("for (stage,id) in (5208..5211).enumerate(){assert_eq!(upper_bedroom_authoring.as_ref().unwrap().id_at(stage),Some(id));}",`for (stage,id) in (5208..5211).enumerate(){assert_eq!(upper_bedroom_authoring.as_ref().unwrap().id_at(stage),Some(id));}

let mut last_upper_remaining_authoring=None;
for (slot,ordinal) in [24usize,25,26,27,28,29].into_iter().enumerate(){
    let preceding=if slot==0 {IfcWallDerivedPredecessor::Wall(upper_bedroom_authoring.as_ref().unwrap())}
        else {IfcWallDerivedPredecessor::Wall(last_upper_remaining_authoring.as_ref().unwrap())};
    let mut group=None;
    let mut turn=|grant|caller.turn(grant,|cx|{
        basin_turn_budget(cx)?;
        Ok(held.original_mut().unwrap().new_wall_sampled_authoring_issued(
            &read,ordinal,preceding,&wall_containment[ordinal],upper_remaining_energy[slot].as_ref().unwrap(),&mut group,cx))
    }).expect("upper wall authoring turn").expect("upper wall authoring");
    assert_eq!(turn(denied),None);
    let first=5211+3*slot as u64;
    assert_eq!((0..16384).find_map(|_|turn(one)),Some(first+2));
    assert_eq!(turn(one),Some(first+2));
    for (stage,id) in (first..first+3).enumerate(){assert_eq!(group.as_ref().unwrap().id_at(stage),Some(id));}
    retire_sweep_states!(last_upper_remaining_authoring);
    last_upper_remaining_authoring=group;
}`);
rep("retire_sweep_states!(upper_bedroom_authoring,upper_bedroom_energy,","retire_sweep_states!(last_upper_remaining_authoring,upper_remaining_energy,upper_bedroom_authoring,upper_bedroom_energy,");
let next=h(s),out=join(g,stage);await mkdir(join(out,"objects"),{recursive:true});await writeFile(join(out,"objects",next),s);let u=JSON.stringify([[path,live,old,next]]);await writeFile(join(out,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:h(u),old,live}));
