import fs from 'node:fs/promises';import {applyPatch,createPatch,parsePatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const root='/Users/ueli/Documents/semio/';const name='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs';let old=await fs.readFile(root+name,'utf8');let s=old;
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};
s=rep(s,'    ("process3_measure_place_member", 12),','    ("process3_measure_place_member", 12),\n    ("process3_measure_spot_weld", 24),\n    ("process3_recipe_spot_weld", 9),');
s=rep(s,'const PROFILE: [FloatColumn; 10]', 'const SPOT: [FloatColumn; 7] = ['+Array.from({length:7},(_,i)=>'FloatColumn::Binary64('+(i+3)+')').join(', ')+'];\nconst PROFILE: [FloatColumn; 10]');
s=rep(s,'        58 => &PROFILE,','        58 => &PROFILE,\n        60 => &SPOT,');
s=rep(s,'        MeasureRecipe::ThroughProfile { .. } => "throughProfile",','        MeasureRecipe::ThroughProfile { .. } => "throughProfile",\n        MeasureRecipe::SpotWeld { .. } => "spotWeld",');
let a='        MeasureRecipe::ThroughProfile { process';let i=s.indexOf(a);if(i<0)throw Error('recipe encode');s=s.slice(0,i)+`        MeasureRecipe::SpotWeld {electrode_radius,nugget_radius,lower_penetration,upper_penetration,stroke,max_stack,throat_reach} => {
            put(out,61,&[Cell::Integer(owner),Cell::Text(electrode_radius),Cell::Text(nugget_radius),Cell::Text(lower_penetration),Cell::Text(upper_penetration),Cell::Text(stroke),Cell::Text(max_stack),Cell::Text(throat_reach)])?;
        }
`+s.slice(i);
a='            ProcessMeasure::PlaceMember {width';i=s.indexOf(a);if(i<0)throw Error('measure encode');s=s.slice(0,i)+`            ProcessMeasure::SpotWeld {lower_input,electrode_radius,nugget_radius,lower_penetration,upper_penetration,stroke,max_stack,throat_reach,..} => {
                put(&mut out,60,&[Cell::Integer(measure),Cell::Text(lower_input),Cell::Real(*electrode_radius),Cell::Real(*nugget_radius),Cell::Real(*lower_penetration),Cell::Real(*upper_penetration),Cell::Real(*stroke),Cell::Real(*max_stack),Cell::Real(*throat_reach)])?;
            }
`+s.slice(i);
a='        "throughProfile" => {';i=s.indexOf(a);if(i<0)throw Error('recipe decode');s=s.slice(0,i)+`        "spotWeld" => {
            let row=rows.one(61,parent,c)?;
            MeasureRecipe::SpotWeld {electrode_radius:text(row,2,c)?,nugget_radius:text(row,3,c)?,lower_penetration:text(row,4,c)?,upper_penetration:text(row,5,c)?,stroke:text(row,6,c)?,max_stack:text(row,7,c)?,throat_reach:text(row,8,c)?}
        }
`+s.slice(i);
a='            "placeMember" => {';i=s.indexOf(a);if(i<0)throw Error('measure decode');s=s.slice(0,i)+`            "spotWeld" => {
                let row=rows.one(60,measure.rowid,c)?;
                ProcessMeasure::SpotWeld {lower_input:text(row,2,c)?,electrode_radius:scalar(row,3,&SPOT,c)?,nugget_radius:scalar(row,4,&SPOT,c)?,lower_penetration:scalar(row,5,&SPOT,c)?,upper_penetration:scalar(row,6,&SPOT,c)?,stroke:scalar(row,7,&SPOT,c)?,max_stack:scalar(row,8,&SPOT,c)?,throat_reach:scalar(row,9,&SPOT,c)?,pose}
            }
`+s.slice(i);
await fs.writeFile(new URL('./spot-sql-rust.patch',import.meta.url),createPatch(name,old,s));console.log('spot native SQL staged atop member overlay');
