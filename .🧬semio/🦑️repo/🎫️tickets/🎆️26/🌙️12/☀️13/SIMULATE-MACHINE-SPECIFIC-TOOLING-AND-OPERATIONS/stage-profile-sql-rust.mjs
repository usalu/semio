import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs';let old=await fs.readFile(file,'utf8'),s=old;
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};
s=rep(s,'    ("process3_measure_annular_drill", 12),','    ("process3_measure_annular_drill", 12),\n    ("process3_recipe_through_profile", 10),\n    ("process3_measure_through_profile", 34),');
s=rep(s,'const ELEVEN: [FloatColumn; 11]', 'const PROFILE: [FloatColumn; 10] = ['+Array.from({length:10},(_,i)=>'FloatColumn::Binary64('+(i+4)+')').join(', ')+'];\nconst ELEVEN: [FloatColumn; 11]');
s=rep(s,'        54 => &ELEVEN,','        54 => &ELEVEN,\n        58 => &PROFILE,');
s=rep(s,'        MeasureRecipe::AnnularDrill { .. } => "annularDrill",','        MeasureRecipe::AnnularDrill { .. } => "annularDrill",\n        MeasureRecipe::ThroughProfile { .. } => "throughProfile",');
let a='        MeasureRecipe::AnnularDrill { diameter';let i=s.indexOf(a);if(i<0)throw Error('recipe encode');s=s.slice(0,i)+`        MeasureRecipe::ThroughProfile { process, edge_start, kerf, nozzle_diameter, standoff, max_standoff, max_thickness, max_length } => {
            put(out,57,&[Cell::Integer(owner),Cell::Text(process.key()),Cell::Integer(i64::from(*edge_start)),Cell::Text(kerf),Cell::Text(nozzle_diameter),Cell::Text(standoff),Cell::Text(max_standoff),Cell::Text(max_thickness),Cell::Text(max_length)])?;
        }
`+s.slice(i);
a='            ProcessMeasure::AnnularDrill { outer_radius';i=s.indexOf(a);if(i<0)throw Error('measure encode');s=s.slice(0,i)+`            ProcessMeasure::ThroughProfile { process,edge_start,kerf,nozzle_diameter,standoff,max_standoff,max_thickness,max_length,path,.. } => {
                put(&mut out,58,&[Cell::Integer(measure),Cell::Text(process.key()),Cell::Integer(i64::from(*edge_start)),Cell::Real(*kerf),Cell::Real(*nozzle_diameter),Cell::Real(*standoff),Cell::Real(*max_standoff),Cell::Real(*max_thickness),Cell::Real(*max_length),Cell::Real(path[0][0]),Cell::Real(path[0][1]),Cell::Real(path[1][0]),Cell::Real(path[1][1])])?;
            }
`+s.slice(i);
a='        "annularDrill" => {';i=s.indexOf(a);if(i<0)throw Error('recipe decode');s=s.slice(0,i)+`        "throughProfile" => {
            let row=rows.one(57,parent,c)?;
            let process=crate::snapshot::ProfileProcess::from_key(row.text(2)?).ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"invalid profile process"))?;
            let edge_start=match row.integer(3)? {0=>false,1=>true,_=>return Err(ValueError::new(ValueRefusalKind::InvalidValue,"invalid edgeStart"))};
            MeasureRecipe::ThroughProfile {process,edge_start,kerf:text(row,4,c)?,nozzle_diameter:text(row,5,c)?,standoff:text(row,6,c)?,max_standoff:text(row,7,c)?,max_thickness:text(row,8,c)?,max_length:text(row,9,c)?}
        }
`+s.slice(i);
a='            "annularDrill" => {';i=s.indexOf(a);if(i<0)throw Error('measure decode');s=s.slice(0,i)+`            "throughProfile" => {
                let row=rows.one(58,measure.rowid,c)?;
                let process=crate::snapshot::ProfileProcess::from_key(row.text(2)?).ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"invalid profile process"))?;
                let edge_start=match row.integer(3)? {0=>false,1=>true,_=>return Err(ValueError::new(ValueRefusalKind::InvalidValue,"invalid edgeStart"))};
                ProcessMeasure::ThroughProfile {process,edge_start,kerf:scalar(row,4,&PROFILE,c)?,nozzle_diameter:scalar(row,5,&PROFILE,c)?,standoff:scalar(row,6,&PROFILE,c)?,max_standoff:scalar(row,7,&PROFILE,c)?,max_thickness:scalar(row,8,&PROFILE,c)?,max_length:scalar(row,9,&PROFILE,c)?,path:[[scalar(row,10,&PROFILE,c)?,scalar(row,11,&PROFILE,c)?],[scalar(row,12,&PROFILE,c)?,scalar(row,13,&PROFILE,c)?]],pose}
            }
`+s.slice(i);
await fs.writeFile(new URL('./profile-sql-rust.patch',import.meta.url),createPatch(file,old,s));console.log('profile native SQL staged');
