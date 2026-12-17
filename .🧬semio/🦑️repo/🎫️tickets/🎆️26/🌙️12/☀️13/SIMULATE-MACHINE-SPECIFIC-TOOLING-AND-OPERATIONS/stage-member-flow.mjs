import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔀️flow-and-scene-converters/🦀️.rs';let old=await fs.readFile(file,'utf8'),s=old;
let a=' | ProcessMeasure::ThroughProfile { .. } => None,',z=' | ProcessMeasure::ThroughProfile { .. } | ProcessMeasure::PlaceMember { .. } => None,';if(s.split(a).length!==3)throw Error('solid matches');s=s.replaceAll(a,z);
let i=s.indexOf('        ProcessMeasure::ThroughProfile { process');if(i<0)throw Error('encode');s=s.slice(0,i)+`        ProcessMeasure::PlaceMember { width,depth,height,material,.. } => {
            for (key,value) in [("width",width),("depth",depth),("height",height)] {params.push(FlowParam {key:key.into(),value:value.to_string()});}
            params.push(FlowParam {key:"material".into(),value:material.key().into()});
        }
`+s.slice(i);
i=s.indexOf('        "throughProfile" =>');if(i<0)throw Error('decode');s=s.slice(0,i)+`        "placeMember" => {
            let materials:Vec<_>=node.params.iter().filter(|p|p.key=="material").collect();
            if materials.len()!=1 {return Err("expected one member material".into());}
            let material=StockMaterial::from_key(&materials[0].value).ok_or("invalid member material")?;
            ProcessMeasure::PlaceMember {width:required_positive("width")?,depth:required_positive("depth")?,height:required_positive("height")?,material,
                pose:Pose {position:[required_finite("posePositionX")?,required_finite("posePositionY")?,required_finite("posePositionZ")?],axis:[required_finite("poseAxisX")?,required_finite("poseAxisY")?,required_finite("poseAxisZ")?],angle:required_finite("poseAngle")?} }
        }
`+s.slice(i);
await fs.writeFile(new URL('./member-flow.patch',import.meta.url),createPatch(file,old,s));console.log('member Flow staged');
