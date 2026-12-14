import{readFile,writeFile,mkdir}from"node:fs/promises";import{join}from"node:path";import{createHash}from"node:crypto";
let g=join(import.meta.dir,"🗑️generated"),stage="house-paid-ground-east-sampled-energy-fixture-delta",old="b7108799ca60d9ff03e3c4b5d3e0165245b6227efe77dd81c2e54355efaa9884",live="df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e";
let path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs";let h=x=>createHash("sha256").update(x).digest("hex");if(h(await readFile(path))!==live)throw Error("live changed");
let s=await readFile(join(g,"house-paid-ground-cross-sampled-energy-fixture-delta","objects",old),"utf8");if(h(s)!==old)throw Error("old mismatch");function rep(a,b){if(s.split(a).length!==2)throw Error("anchor "+a);s=s.replace(a,b)}
rep("                                                                    let mut ground_bay_energy=None;","                                                                    let mut ground_east_energy=[const { None };2];\n                                                                    let mut ground_bay_energy=None;");
rep("                                                                            retire_sweep_states!(bay_new_thermal,bay_new_absence);",`                                                                            retire_sweep_states!(bay_new_thermal,bay_new_absence);
                                                                            for (slot,wall_ordinal) in [13usize,14].into_iter().enumerate(){
                                                                                let mut east_thermal=basin_turns!(cx,OriginalWallThermalStack::admit(&read,revision,wall_ordinal,cx));
                                                                                assert_eq!(basin_turns!(cx,east_thermal.as_mut().unwrap().step(&read,wall_ordinal,cx).map(|done|done.then_some(()))),Some(()));
                                                                                let mut east_absence=basin_turns!(cx,OriginalWallNoThermalOverride::admit(&read,revision,wall_ordinal,cx));
                                                                                assert_eq!(basin_turns!(cx,east_absence.as_mut().unwrap().step(&read,wall_ordinal,cx).map(|done|done.then_some(()))),Some(()));
                                                                                ground_east_energy[slot]=basin_turns!(cx,OriginalNewWallSampledEnergySurface::admit(&read,revision,ordinal,wall_ordinal,cx));
                                                                                assert!(ground_east_energy[slot].is_some());
                                                                                assert!((0..(1<<21)).any(|_|{
                                                                                    let request=ground_east_energy[slot].as_ref().unwrap().requested();
                                                                                    let frame=request.and_then(|index|opening_finish_frames.get(index)).and_then(Option::as_ref);
                                                                                    caller.turn(one,|cx|{
                                                                                        basin_turn_budget(cx)?;
                                                                                        Ok(ground_east_energy[slot].as_mut().unwrap().step(&read,ordinal,wall_ordinal,outline,gross.as_ref().unwrap(),&cover,&shapes,east_thermal.as_ref().unwrap(),east_absence.as_ref().unwrap(),frame,cx))
                                                                                    }).expect("ground east energy turn").expect("ground east energy")
                                                                                }));
                                                                                retire_sweep_states!(east_thermal,east_absence);
                                                                            }`);
rep("for (stage,id) in (5177..5180).enumerate(){assert_eq!(ground_cross_authoring.as_ref().unwrap().id_at(stage),Some(id));}",`for (stage,id) in (5177..5180).enumerate(){assert_eq!(ground_cross_authoring.as_ref().unwrap().id_at(stage),Some(id));}

let mut last_ground_east_authoring=None;
for (slot,ordinal) in [13usize,14].into_iter().enumerate(){
    let preceding=if slot==0 {IfcWallDerivedPredecessor::Wall(ground_cross_authoring.as_ref().unwrap())}
        else {IfcWallDerivedPredecessor::Wall(last_ground_east_authoring.as_ref().unwrap())};
    let mut group=None;
    let mut turn=|grant|caller.turn(grant,|cx|{
        basin_turn_budget(cx)?;
        Ok(held.original_mut().unwrap().new_wall_sampled_authoring_issued(
            &read,ordinal,preceding,&wall_containment[ordinal],ground_east_energy[slot].as_ref().unwrap(),&mut group,cx))
    }).expect("ground east authoring turn").expect("ground east authoring");
    assert_eq!(turn(denied),None);
    let first=5180+3*slot as u64;
    assert_eq!((0..16384).find_map(|_|turn(one)),Some(first+2));
    assert_eq!(turn(one),Some(first+2));
    for (stage,id) in (first..first+3).enumerate(){assert_eq!(group.as_ref().unwrap().id_at(stage),Some(id));}
    retire_sweep_states!(last_ground_east_authoring);
    last_ground_east_authoring=group;
}`);
rep("retire_sweep_states!(ground_cross_authoring,ground_cross_energy,","retire_sweep_states!(last_ground_east_authoring,ground_east_energy,ground_cross_authoring,ground_cross_energy,");
let next=h(s),out=join(g,stage);await mkdir(join(out,"objects"),{recursive:true});await writeFile(join(out,"objects",next),s);let u=JSON.stringify([[path,live,old,next]]);await writeFile(join(out,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:h(u),old,live}));
