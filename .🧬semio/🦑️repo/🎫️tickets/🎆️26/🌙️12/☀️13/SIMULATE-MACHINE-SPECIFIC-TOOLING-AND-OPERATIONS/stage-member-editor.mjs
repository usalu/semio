import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const base='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/';let patches=[];
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};async function edit(p,f){let s=await fs.readFile(base+p,'utf8');patches.push(createPatch(p,s,f(s)));}
await edit('✏️editor/🗣️terminology/🦀️.rs',s=>{
 s=rep(s,'        through_profile: native_en', '        place_member: native_en "Place Member", native_de "Bauteil platzieren", reuse_en "Place Member", reuse_de "Bauteil platzieren";\n        member_material: native_en "Material", native_de "Werkstoff", reuse_en "Material", reuse_de "Werkstoff";\n        through_profile: native_en');
 s=rep(s,'        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ThroughProfile { .. } => "scissors",','        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ThroughProfile { .. } => "scissors",\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PlaceMember { .. } => "box",');
 return rep(s,'        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ThroughProfile { .. } => labels.through_profile,','        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ThroughProfile { .. } => labels.through_profile,\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::PlaceMember { .. } => labels.place_member,');
});
await edit('✏️editor/📌️panels/👁️preview/🦀️.rs',s=>{let a='        ProcessMeasure::ThroughProfile { process';let i=s.indexOf(a);if(i<0)throw Error('preview');return s.slice(0,i)+'        ProcessMeasure::PlaceMember {width,depth,height,..} => format!("{} × {} × {} mm",millimetres(*width),millimetres(*depth),millimetres(*height)),\n'+s.slice(i)});
await edit('✏️editor/📌️panels/🔍️inspection/🦀️.rs',s=>{
 let a='        ProcessMeasure::ThroughProfile { process';let i=s.indexOf(a);if(i<0)throw Error('inspection');let q=`        ProcessMeasure::PlaceMember {width,depth,height,material,pose} => {
            push_field(&mut fields,"process3d-play-inspector.step.member-width",labels.field_width.as_str(),width);
            push_field(&mut fields,"process3d-play-inspector.step.member-depth",labels.field_depth.as_str(),depth);
            push_field(&mut fields,"process3d-play-inspector.step.member-height",labels.field_height.as_str(),height);
            let name=match (material,labels.is_de()) { (semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Concrete,true)=>"Beton",(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Concrete,false)=>"Concrete",(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::FreshConcrete,true)=>"Frischbeton",(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::FreshConcrete,false)=>"Fresh concrete",(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::MildSteel,true)=>"Baustahl",(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::MildSteel,false)=>"Mild steel",(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Timber,true)=>"Holz",(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Timber,false)=>"Timber" };
            push_field(&mut fields,"process3d-play-inspector.step.member-material",labels.member_material.as_str(),name);
            for (id,label,value) in [("x",labels.field_pos_x.as_str(),pose.position[0]),("y",labels.field_pos_y.as_str(),pose.position[1]),("z",labels.field_pos_z.as_str(),pose.position[2])] {push_field(&mut fields,format!("process3d-play-inspector.step.{id}"),label,value);}
        }
`;s=s.slice(0,i)+q+s.slice(i);return rep(s,' | ProcessMeasure::ThroughProfile { pose, .. } => pose.position,',' | ProcessMeasure::ThroughProfile { pose, .. } | ProcessMeasure::PlaceMember { pose, .. } => pose.position,');
});
await edit('✏️editor/🎮️commands/🔎️inspector/🦀️.rs',s=>{
 s=rep(s,'    if matches!(step.measure, ProcessMeasure::AnnularDrill { .. } | ProcessMeasure::ThroughProfile { .. }) { return None; }','    if matches!(step.measure, ProcessMeasure::AnnularDrill { .. } | ProcessMeasure::ThroughProfile { .. } | ProcessMeasure::PlaceMember { .. }) { return None; }');
 s=rep(s,' | ProcessMeasure::ThroughProfile { .. } => return None,',' | ProcessMeasure::ThroughProfile { .. } | ProcessMeasure::PlaceMember { .. } => return None,');
 return rep(s,' | ProcessMeasure::ThroughProfile { .. } => None,',' | ProcessMeasure::ThroughProfile { .. } | ProcessMeasure::PlaceMember { .. } => None,');
});
await edit('✏️editor/📌️panels/🗿️artifact/🦀️.rs',s=>{s=rep(s,'            ProcessMeasure::ThroughProfile { .. } => TreeMeasureKind::ThroughProfile,','            ProcessMeasure::ThroughProfile { .. } => TreeMeasureKind::ThroughProfile,\n            ProcessMeasure::PlaceMember { .. } => TreeMeasureKind::PlaceMember,');return rep(s,'        TreeMeasureKind::ThroughProfile => "scissors",','        TreeMeasureKind::ThroughProfile => "scissors",\n        TreeMeasureKind::PlaceMember => "box",');});
await fs.writeFile(new URL('./member-editor.patch',import.meta.url),patches.join(''));console.log('member editor staged');
