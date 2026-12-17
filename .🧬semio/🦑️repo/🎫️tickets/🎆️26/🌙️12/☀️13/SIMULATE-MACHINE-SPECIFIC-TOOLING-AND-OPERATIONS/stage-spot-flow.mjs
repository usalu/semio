import fs from 'node:fs/promises';import {applyPatch,createPatch,parsePatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const root='/Users/ueli/Documents/semio/';const name='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔀️flow-and-scene-converters/🦀️.rs';let old=await fs.readFile(root+name,'utf8');let s=old;
let a=' | ProcessMeasure::PlaceMember { .. } => None,',z=' | ProcessMeasure::PlaceMember { .. } | ProcessMeasure::SpotWeld { .. } => None,';if(s.split(a).length!==3)throw Error('solid matches');s=s.replaceAll(a,z);
let i=s.indexOf('        ProcessMeasure::PlaceMember { width');if(i<0)throw Error('encode');s=s.slice(0,i)+`        ProcessMeasure::SpotWeld { lower_input,electrode_radius,nugget_radius,lower_penetration,upper_penetration,stroke,max_stack,throat_reach,.. } => {
            params.push(FlowParam {key:"lowerInput".into(),value:lower_input.clone()});
            for (key,value) in [("electrodeRadius",electrode_radius),("nuggetRadius",nugget_radius),("lowerPenetration",lower_penetration),("upperPenetration",upper_penetration),("stroke",stroke),("maxStack",max_stack),("throatReach",throat_reach)] {params.push(FlowParam {key:key.into(),value:value.to_string()});}
        }
`+s.slice(i);
i=s.indexOf('        "placeMember" =>');if(i<0)throw Error('decode');s=s.slice(0,i)+`        "spotWeld" => {
            let lower:Vec<_>=node.params.iter().filter(|p|p.key=="lowerInput").collect();
            if lower.len()!=1 || lower[0].value.is_empty() {return Err("invalid lower weld input".into());}
            ProcessMeasure::SpotWeld {lower_input:lower[0].value.clone(),electrode_radius:required_positive("electrodeRadius")?,nugget_radius:required_positive("nuggetRadius")?,lower_penetration:required_positive("lowerPenetration")?,upper_penetration:required_positive("upperPenetration")?,stroke:required_positive("stroke")?,max_stack:required_positive("maxStack")?,throat_reach:required_positive("throatReach")?,
                pose:Pose {position:[required_finite("posePositionX")?,required_finite("posePositionY")?,required_finite("posePositionZ")?],axis:[required_finite("poseAxisX")?,required_finite("poseAxisY")?,required_finite("poseAxisZ")?],angle:required_finite("poseAngle")?} }
        }
`+s.slice(i);
await fs.writeFile(new URL('./spot-flow.patch',import.meta.url),createPatch(name,old,s));console.log('spot Flow staged atop member overlay');
