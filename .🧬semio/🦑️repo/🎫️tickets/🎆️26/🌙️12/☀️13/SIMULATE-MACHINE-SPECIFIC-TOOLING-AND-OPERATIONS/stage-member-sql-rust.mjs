import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs';let old=await fs.readFile(file,'utf8'),s=old;
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};
s=rep(s,'    ("process3_measure_through_profile", 34),','    ("process3_measure_through_profile", 34),\n    ("process3_measure_place_member", 12),');
s=rep(s,'        5 | 37 | 42 | 46 | 56 => &THREE,','        5 | 37 | 42 | 46 | 56 | 59 => &THREE,');
let a='            ProcessMeasure::ThroughProfile { process';let i=s.indexOf(a);if(i<0)throw Error('measure encode');s=s.slice(0,i)+`            ProcessMeasure::PlaceMember {width,depth,height,material,..} => {
                put(&mut out,59,&[Cell::Integer(measure),Cell::Real(*width),Cell::Real(*depth),Cell::Real(*height),Cell::Text(material.key())])?;
            }
`+s.slice(i);
a='            "throughProfile" => {';i=s.indexOf(a);if(i<0)throw Error('measure decode');s=s.slice(0,i)+`            "placeMember" => {
                let row=rows.one(59,measure.rowid,c)?;
                let material=crate::snapshot::StockMaterial::from_key(row.text(5)?).ok_or_else(||ValueError::new(ValueRefusalKind::InvalidValue,"invalid member material"))?;
                ProcessMeasure::PlaceMember {width:scalar(row,2,&THREE,c)?,depth:scalar(row,3,&THREE,c)?,height:scalar(row,4,&THREE,c)?,material,pose}
            }
`+s.slice(i);
await fs.writeFile(new URL('./member-sql-rust.patch',import.meta.url),createPatch(file,old,s));console.log('member native SQL staged');
