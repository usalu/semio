import{readFile,writeFile,mkdir}from"node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="house-paid-upper-bath-sampled-energy-fixture-delta",old="6e82be603a1e0c55a0b8e222e2580e3f4d9d1416fdeb3577718ff98d782ef863",live="df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e";
let path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs";let h=x=>createHash("sha256").update(x).digest("hex");if(h(await readFile(path))!==live)throw Error("live changed");
let s=await readFile(join(g,"house-ifc2x3-third-wall-frontier-fixture-1250-delta","objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");function rep(a,b){if(s.split(a).length!==2)throw Error("anchor "+a);s=s.replace(a,b)}
rep("                                                                    let mut later_room_quantities=[const { None };7];","                                                                    let mut upper_bath_energy=[const { None };2];\n                                                                    let mut later_room_quantities=[const { None };7];");
rep("                                                                        let mut opening_area=basin_turns!(cx,OriginalRoomOpeningArea::admit(outline,&cover,&read,revision,ordinal,cx));",`                                                                        if ordinal==9 {
                                                                            for (slot,wall_ordinal) in [20usize,21].into_iter().enumerate(){
                                                                                let mut bath_thermal=basin_turns!(cx,OriginalWallThermalStack::admit(&read,revision,wall_ordinal,cx));
                                                                                assert_eq!(basin_turns!(cx,bath_thermal.as_mut().unwrap().step(&read,wall_ordinal,cx).map(|done|done.then_some(()))),Some(()));
                                                                                let mut bath_absence=basin_turns!(cx,OriginalWallNoThermalOverride::admit(&read,revision,wall_ordinal,cx));
                                                                                assert_eq!(basin_turns!(cx,bath_absence.as_mut().unwrap().step(&read,wall_ordinal,cx).map(|done|done.then_some(()))),Some(()));
                                                                                upper_bath_energy[slot]=basin_turns!(cx,OriginalNewWallSampledEnergySurface::admit(&read,revision,ordinal,wall_ordinal,cx));
                                                                                assert!(upper_bath_energy[slot].is_some());
                                                                                assert!((0..(1<<21)).any(|_|{
                                                                                    let request=upper_bath_energy[slot].as_ref().unwrap().requested();
                                                                                    let frame=request.and_then(|index|opening_finish_frames.get(index)).and_then(Option::as_ref);
                                                                                    caller.turn(one,|cx|{
                                                                                        basin_turn_budget(cx)?;
                                                                                        Ok(upper_bath_energy[slot].as_mut().unwrap().step(&read,ordinal,wall_ordinal,outline,gross.as_ref().unwrap(),&cover,&shapes,bath_thermal.as_ref().unwrap(),bath_absence.as_ref().unwrap(),frame,cx))
                                                                                    }).expect("upper bath energy turn").expect("upper bath energy")
                                                                                }));
                                                                                retire_sweep_states!(bath_thermal,bath_absence);
                                                                            }
                                                                        }
                                                                        let mut opening_area=basin_turns!(cx,OriginalRoomOpeningArea::admit(outline,&cover,&read,revision,ordinal,cx));`);
rep("for (stage,id) in (5196..5199).enumerate(){assert_eq!(ground_west_authoring.as_ref().unwrap().id_at(stage),Some(id));}",`for (stage,id) in (5196..5199).enumerate(){assert_eq!(ground_west_authoring.as_ref().unwrap().id_at(stage),Some(id));}

let mut last_upper_bath_authoring=None;
for (slot,ordinal) in [20usize,21].into_iter().enumerate(){
    let preceding=if slot==0 {IfcWallDerivedPredecessor::Wall(ground_west_authoring.as_ref().unwrap())}
        else {IfcWallDerivedPredecessor::Wall(last_upper_bath_authoring.as_ref().unwrap())};
    let mut group=None;
    let mut turn=|grant|caller.turn(grant,|cx|{
        basin_turn_budget(cx)?;
        Ok(held.original_mut().unwrap().new_wall_sampled_authoring_issued(
            &read,ordinal,preceding,&wall_containment[ordinal],upper_bath_energy[slot].as_ref().unwrap(),&mut group,cx))
    }).expect("upper bath authoring turn").expect("upper bath authoring");
    assert_eq!(turn(denied),None);
    let first=5199+3*slot as u64;
    assert_eq!((0..16384).find_map(|_|turn(one)),Some(first+2));
    assert_eq!(turn(one),Some(first+2));
    for (stage,id) in (first..first+3).enumerate(){assert_eq!(group.as_ref().unwrap().id_at(stage),Some(id));}
    retire_sweep_states!(last_upper_bath_authoring);
    last_upper_bath_authoring=group;
}`);
rep("retire_sweep_states!(ground_west_authoring,ground_west_energy,","retire_sweep_states!(last_upper_bath_authoring,upper_bath_energy,ground_west_authoring,ground_west_energy,");
let next=h(s),out=join(g,stage);await mkdir(join(out,"objects"),{recursive:true});await writeFile(join(out,"objects",next),s);let u=JSON.stringify([[path,live,old,next]]);await writeFile(join(out,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:h(u),old,live}));
