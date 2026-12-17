import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔀️flow-and-scene-converters/🦀️.rs';
let old=await fs.readFile(file,'utf8'),s=old;
let a=' | ProcessMeasure::AirBend { .. } => None,',z=' | ProcessMeasure::AirBend { .. } | ProcessMeasure::BandSawCurve { .. } => None,';if(s.split(a).length!==3)throw Error('solid matches');s=s.replaceAll(a,z);
let i=s.indexOf('        ProcessMeasure::AirBend { die_opening');if(i<0)throw Error('encode anchor');
s=s.slice(0,i)+`        ProcessMeasure::BandSawCurve { kerf, blade_width, minimum_radius, throat_depth, max_cut_height, path, .. } => {
            for (key,value) in [("kerf",kerf),("bladeWidth",blade_width),("minimumRadius",minimum_radius),("throatDepth",throat_depth),("maxCutHeight",max_cut_height)] { params.push(FlowParam { key:key.into(),value:value.to_string() }); }
            for (index, point) in path.iter().enumerate() { for (axis, value) in point.iter().enumerate() { params.push(FlowParam { key:format!("path{index}{}", if axis == 0 { "X" } else { "Y" }), value:value.to_string() }); } }
        }
`+s.slice(i);
i=s.indexOf('        "airBend" => ProcessMeasure::AirBend');if(i<0)throw Error('decode anchor');
s=s.slice(0,i)+`        "bandSawCurve" => ProcessMeasure::BandSawCurve {
            kerf: required_positive("kerf")?, blade_width: required_positive("bladeWidth")?, minimum_radius: required_positive("minimumRadius")?, throat_depth: required_positive("throatDepth")?, max_cut_height: required_positive("maxCutHeight")?,
            path: [[required_finite("path0X")?,required_finite("path0Y")?],[required_finite("path1X")?,required_finite("path1Y")?],[required_finite("path2X")?,required_finite("path2Y")?]],
            pose: Pose { position: [required_finite("posePositionX")?,required_finite("posePositionY")?,required_finite("posePositionZ")?], axis: [required_finite("poseAxisX")?,required_finite("poseAxisY")?,required_finite("poseAxisZ")?], angle: required_finite("poseAngle")? },
        },
`+s.slice(i);
await fs.writeFile(new URL('./band-flow.patch',import.meta.url),createPatch(file,old,s));console.log('Flow staged');
