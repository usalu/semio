import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs';let old=await fs.readFile(file,'utf8'),s=old;
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};
s=rep(s,'    ("process3_measure_through_profile", 34),','    ("process3_measure_through_profile", 34),\n    ("process3_recipe_thread_tap", 8),\n    ("process3_measure_thread_tap", 18),');
s=rep(s,'        45 | 48 => &FIVE,','        45 | 48 | 60 => &FIVE,');
s=rep(s,'        MeasureRecipe::ThroughProfile { .. } => "throughProfile",','        MeasureRecipe::ThroughProfile { .. } => "throughProfile",\n        MeasureRecipe::ThreadTap { .. } => "threadTap",');
let a='        MeasureRecipe::ThroughProfile { process';let i=s.indexOf(a);if(i<0)throw Error('recipe encode');s=s.slice(0,i)+`        MeasureRecipe::ThreadTap {minor_radius,major_radius,pitch,stroke_depth,lead_length,required_material} => {
            if *required_material != crate::snapshot::StockMaterial::MildSteel {return Err(ValueError::new(ValueRefusalKind::InvalidValue,"invalid tap material"));}
            put(out,59,&[Cell::Integer(owner),Cell::Text(minor_radius),Cell::Text(major_radius),Cell::Text(pitch),Cell::Text(stroke_depth),Cell::Text(lead_length),Cell::Text(required_material.key())])?;
        }
`+s.slice(i);
a='            ProcessMeasure::ThroughProfile { process';i=s.indexOf(a);if(i<0)throw Error('measure encode');s=s.slice(0,i)+`            ProcessMeasure::ThreadTap {minor_radius,major_radius,pitch,stroke_depth,lead_length,required_material,..} => {
                if *required_material != crate::snapshot::StockMaterial::MildSteel {return Err(ValueError::new(ValueRefusalKind::InvalidValue,"invalid tap material"));}
                put(&mut out,60,&[Cell::Integer(measure),Cell::Real(*minor_radius),Cell::Real(*major_radius),Cell::Real(*pitch),Cell::Real(*stroke_depth),Cell::Real(*lead_length),Cell::Text(required_material.key())])?;
            }
`+s.slice(i);
a='        "throughProfile" => {';i=s.indexOf(a);if(i<0)throw Error('recipe decode');s=s.slice(0,i)+`        "threadTap" => {
            let row=rows.one(59,parent,c)?;if row.text(7)?!="mildSteel" {return Err(ValueError::new(ValueRefusalKind::InvalidValue,"invalid tap material"));}
            MeasureRecipe::ThreadTap {minor_radius:text(row,2,c)?,major_radius:text(row,3,c)?,pitch:text(row,4,c)?,stroke_depth:text(row,5,c)?,lead_length:text(row,6,c)?,required_material:crate::snapshot::StockMaterial::MildSteel}
        }
`+s.slice(i);
a='            "throughProfile" => {';i=s.indexOf(a);if(i<0)throw Error('measure decode');s=s.slice(0,i)+`            "threadTap" => {
                let row=rows.one(60,measure.rowid,c)?;if row.text(7)?!="mildSteel" {return Err(ValueError::new(ValueRefusalKind::InvalidValue,"invalid tap material"));}
                ProcessMeasure::ThreadTap {minor_radius:scalar(row,2,&FIVE,c)?,major_radius:scalar(row,3,&FIVE,c)?,pitch:scalar(row,4,&FIVE,c)?,stroke_depth:scalar(row,5,&FIVE,c)?,lead_length:scalar(row,6,&FIVE,c)?,required_material:crate::snapshot::StockMaterial::MildSteel,pose}
            }
`+s.slice(i);
await fs.writeFile(new URL('./tap-sql-rust.patch',import.meta.url),createPatch(file,old,s));console.log('tap native SQL staged');
