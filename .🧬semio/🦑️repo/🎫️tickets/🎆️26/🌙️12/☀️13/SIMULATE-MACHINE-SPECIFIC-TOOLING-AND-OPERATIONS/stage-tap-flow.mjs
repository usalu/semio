import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔀️flow-and-scene-converters/🦀️.rs';let old=await fs.readFile(file,'utf8'),s=old;
let a=' | ProcessMeasure::ThroughProfile { .. } => None,',z=' | ProcessMeasure::ThroughProfile { .. } | ProcessMeasure::ThreadTap { .. } => None,';if(s.split(a).length!==3)throw Error('solid matches');s=s.replaceAll(a,z);
let i=s.indexOf('        ProcessMeasure::ThroughProfile { process');if(i<0)throw Error('encode');s=s.slice(0,i)+`        ProcessMeasure::ThreadTap { minor_radius,major_radius,pitch,stroke_depth,lead_length,required_material,.. } => {
            for (key,value) in [("minorRadius",minor_radius),("majorRadius",major_radius),("pitch",pitch),("strokeDepth",stroke_depth),("leadLength",lead_length)] { params.push(FlowParam {key:key.into(),value:value.to_string()}); }
            params.push(FlowParam {key:"requiredMaterial".into(),value:required_material.key().into()});
        }
`+s.slice(i);
i=s.indexOf('        "throughProfile" =>');if(i<0)throw Error('decode');s=s.slice(0,i)+`        "threadTap" => {
            let materials:Vec<_>=node.params.iter().filter(|p|p.key=="requiredMaterial").collect();
            if materials.len()!=1 || materials[0].value!="mildSteel" {return Err("invalid tap material".into());}
            ProcessMeasure::ThreadTap {minor_radius:required_positive("minorRadius")?,major_radius:required_positive("majorRadius")?,pitch:required_positive("pitch")?,stroke_depth:required_positive("strokeDepth")?,lead_length:required_positive("leadLength")?,required_material:StockMaterial::MildSteel,
                pose:Pose {position:[required_finite("posePositionX")?,required_finite("posePositionY")?,required_finite("posePositionZ")?],axis:[required_finite("poseAxisX")?,required_finite("poseAxisY")?,required_finite("poseAxisZ")?],angle:required_finite("poseAngle")?} }
        }
`+s.slice(i);
await fs.writeFile(new URL('./tap-flow.patch',import.meta.url),createPatch(file,old,s));console.log('tap Flow staged');
