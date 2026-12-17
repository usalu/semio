import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔀️flow-and-scene-converters/🦀️.rs';let old=await fs.readFile(file,'utf8'),s=old;
s=s.replace('ProcessWorkingScene, StepOrigin, StockMaterial, WorkingSolid','ProcessWorkingScene, ProfileProcess, StepOrigin, StockMaterial, WorkingSolid');
let a=' | ProcessMeasure::AnnularDrill { .. } => None,',z=' | ProcessMeasure::AnnularDrill { .. } | ProcessMeasure::ThroughProfile { .. } => None,';if(s.split(a).length!==3)throw Error('solid matches');s=s.replaceAll(a,z);
let i=s.indexOf('        ProcessMeasure::AnnularDrill { outer_radius');if(i<0)throw Error('encode');s=s.slice(0,i)+`        ProcessMeasure::ThroughProfile { process, edge_start, kerf, nozzle_diameter, standoff, max_standoff, max_thickness, max_length, path, .. } => {
            for (key,value) in [("kerf",kerf),("nozzleDiameter",nozzle_diameter),("standoff",standoff),("maxStandoff",max_standoff),("maxThickness",max_thickness),("maxLength",max_length)] { params.push(FlowParam { key:key.into(),value:value.to_string() }); }
            params.push(FlowParam { key:"process".into(),value:process.key().into() });params.push(FlowParam { key:"edgeStart".into(),value:edge_start.to_string() });
            for (index,point) in path.iter().enumerate() {for (axis,value) in point.iter().enumerate(){params.push(FlowParam {key:format!("path{index}{}",if axis==0{"X"}else{"Y"}),value:value.to_string()});}}
        }
`+s.slice(i);
i=s.indexOf('        "annularDrill" =>');if(i<0)throw Error('decode');s=s.slice(0,i)+`        "throughProfile" => {
            let single = |key:&str| -> Result<&str,String> { let mut values=node.params.iter().filter(|p|p.key==key);let v=values.next().ok_or_else(||format!("missing {key}"))?;if values.next().is_some(){return Err(format!("duplicate {key}"))}Ok(v.value.as_str()) };
            let process=ProfileProcess::from_key(single("process")?).ok_or("invalid profile process")?;
            let edge_start=match single("edgeStart")? {"true"=>true,"false"=>false,_=>return Err("invalid edgeStart".into())};
            ProcessMeasure::ThroughProfile { process,edge_start,kerf:required_positive("kerf")?,nozzle_diameter:required_positive("nozzleDiameter")?,standoff:required_finite("standoff")?,max_standoff:required_positive("maxStandoff")?,max_thickness:required_positive("maxThickness")?,max_length:required_positive("maxLength")?,
                path:[[required_finite("path0X")?,required_finite("path0Y")?],[required_finite("path1X")?,required_finite("path1Y")?]],pose:Pose {position:[required_finite("posePositionX")?,required_finite("posePositionY")?,required_finite("posePositionZ")?],axis:[required_finite("poseAxisX")?,required_finite("poseAxisY")?,required_finite("poseAxisZ")?],angle:required_finite("poseAngle")?} }
        }
`+s.slice(i);
await fs.writeFile(new URL('./profile-flow.patch',import.meta.url),createPatch(file,old,s));console.log('profile Flow staged');
