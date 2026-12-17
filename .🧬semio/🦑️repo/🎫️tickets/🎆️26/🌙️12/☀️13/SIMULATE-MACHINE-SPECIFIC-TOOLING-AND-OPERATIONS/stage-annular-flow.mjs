import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔀️flow-and-scene-converters/🦀️.rs';let old=await fs.readFile(file,'utf8'),s=old;
s=s.replace('ProcessWorkingScene, StepOrigin, WorkingSolid','ProcessWorkingScene, StepOrigin, StockMaterial, WorkingSolid');
let a=' | ProcessMeasure::BandSawCurve { .. } => None,',z=' | ProcessMeasure::BandSawCurve { .. } | ProcessMeasure::AnnularDrill { .. } => None,';if(s.split(a).length!==3)throw Error('solid matches');s=s.replaceAll(a,z);
let i=s.indexOf('        ProcessMeasure::BandSawCurve { kerf');if(i<0)throw Error('encode');s=s.slice(0,i)+`        ProcessMeasure::AnnularDrill { outer_radius, wall_thickness, stroke_depth, required_material, .. } => {
            for (key,value) in [("outerRadius",outer_radius),("wallThickness",wall_thickness),("strokeDepth",stroke_depth)] { params.push(FlowParam { key:key.into(),value:value.to_string() }); }
            params.push(FlowParam { key:"requiredMaterial".into(),value:required_material.key().into() });
        }
`+s.slice(i);
i=s.indexOf('        "bandSawCurve" =>');if(i<0)throw Error('decode');s=s.slice(0,i)+`        "annularDrill" => {
            let materials: Vec<_> = node.params.iter().filter(|parameter| parameter.key == "requiredMaterial").collect();
            if materials.len()!=1 { return Err("expected one requiredMaterial parameter".into()); }
            let required_material = match materials[0].value.as_str() { "concrete" => StockMaterial::Concrete, "mildSteel" => StockMaterial::MildSteel, _ => return Err("invalid annular material".into()) };
            ProcessMeasure::AnnularDrill { outer_radius:required_positive("outerRadius")?,wall_thickness:required_positive("wallThickness")?,stroke_depth:required_positive("strokeDepth")?,required_material,
                pose:Pose { position:[required_finite("posePositionX")?,required_finite("posePositionY")?,required_finite("posePositionZ")?],axis:[required_finite("poseAxisX")?,required_finite("poseAxisY")?,required_finite("poseAxisZ")?],angle:required_finite("poseAngle")? } }
        }
`+s.slice(i);
await fs.writeFile(new URL('./annular-flow.patch',import.meta.url),createPatch(file,old,s));console.log('annular Flow staged');
