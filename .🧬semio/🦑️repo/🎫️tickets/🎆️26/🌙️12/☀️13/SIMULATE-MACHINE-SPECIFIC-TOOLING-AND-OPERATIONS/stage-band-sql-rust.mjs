import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const base='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/';let patches=[];
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};
async function edit(p,f){let s=await fs.readFile(base+p,'utf8');patches.push(createPatch(p,s,f(s)));}
await edit('🦀️.rs',s=>{
 s=rep(s,'    ("process3_measure_air_bend", 23),','    ("process3_measure_air_bend", 23),\n    ("process3_recipe_band_saw_curve", 7),\n    ("process3_measure_band_saw_curve", 35),');
 s=rep(s,'const POSE: [FloatColumn; 7]', 'const ELEVEN: [FloatColumn; 11] = ['+Array.from({length:11},(_,i)=>'FloatColumn::Binary64('+(i+2)+')').join(', ')+'];\nconst POSE: [FloatColumn; 7]');
 s=rep(s,'        50 => &FOUR,','        50 => &FOUR,\n        54 => &ELEVEN,');
 s=rep(s,'        MeasureRecipe::AirBend { .. } => "airBend",','        MeasureRecipe::AirBend { .. } => "airBend",\n        MeasureRecipe::BandSawCurve { .. } => "bandSawCurve",');
 let a='        MeasureRecipe::AirBend { die_opening';let i=s.indexOf(a);if(i<0)throw Error('recipe encode');
 s=s.slice(0,i)+`        MeasureRecipe::BandSawCurve { kerf, blade_width, minimum_radius, throat_depth, max_cut_height } => {
            put(out, 53, &[Cell::Integer(owner), Cell::Text(kerf), Cell::Text(blade_width), Cell::Text(minimum_radius), Cell::Text(throat_depth), Cell::Text(max_cut_height)])?;
        }
`+s.slice(i);
 a='            ProcessMeasure::AirBend { die_opening';i=s.indexOf(a);if(i<0)throw Error('measure encode');
 s=s.slice(0,i)+`            ProcessMeasure::BandSawCurve { kerf, blade_width, minimum_radius, throat_depth, max_cut_height, path, .. } => {
                put(&mut out, 54, &[Cell::Integer(measure), Cell::Real(*kerf), Cell::Real(*blade_width), Cell::Real(*minimum_radius), Cell::Real(*throat_depth), Cell::Real(*max_cut_height), Cell::Real(path[0][0]), Cell::Real(path[0][1]), Cell::Real(path[1][0]), Cell::Real(path[1][1]), Cell::Real(path[2][0]), Cell::Real(path[2][1])])?;
            }
`+s.slice(i);
 a='        "airBend" => {';i=s.indexOf(a);if(i<0)throw Error('recipe decode');
 s=s.slice(0,i)+`        "bandSawCurve" => {
            let row = rows.one(53, parent, c)?;
            MeasureRecipe::BandSawCurve { kerf:text(row,2,c)?, blade_width:text(row,3,c)?, minimum_radius:text(row,4,c)?, throat_depth:text(row,5,c)?, max_cut_height:text(row,6,c)? }
        }
`+s.slice(i);
 a='            "airBend" => {';i=s.indexOf(a);if(i<0)throw Error('measure decode');
 s=s.slice(0,i)+`            "bandSawCurve" => {
                let row = rows.one(54, measure.rowid, c)?;
                ProcessMeasure::BandSawCurve { kerf:scalar(row,2,&ELEVEN,c)?, blade_width:scalar(row,3,&ELEVEN,c)?, minimum_radius:scalar(row,4,&ELEVEN,c)?, throat_depth:scalar(row,5,&ELEVEN,c)?, max_cut_height:scalar(row,6,&ELEVEN,c)?, path:[[scalar(row,7,&ELEVEN,c)?,scalar(row,8,&ELEVEN,c)?],[scalar(row,9,&ELEVEN,c)?,scalar(row,10,&ELEVEN,c)?],[scalar(row,11,&ELEVEN,c)?,scalar(row,12,&ELEVEN,c)?]], pose }
            }
`+s.slice(i);return s;
});
await fs.writeFile(new URL('./band-sql-rust.patch',import.meta.url),patches.join(''));console.log('Native SQL staged');
