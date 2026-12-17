import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs';let old=await fs.readFile(file,'utf8'),s=old;
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};
s=rep(s,'    ("process3_measure_band_saw_curve", 35),','    ("process3_measure_band_saw_curve", 35),\n    ("process3_recipe_annular_drill", 6),\n    ("process3_measure_annular_drill", 12),');
s=rep(s,'        5 | 37 | 42 | 46 => &THREE,','        5 | 37 | 42 | 46 | 56 => &THREE,');
s=rep(s,'        MeasureRecipe::BandSawCurve { .. } => "bandSawCurve",','        MeasureRecipe::BandSawCurve { .. } => "bandSawCurve",\n        MeasureRecipe::AnnularDrill { .. } => "annularDrill",');
let a='        MeasureRecipe::BandSawCurve { kerf';let i=s.indexOf(a);if(i<0)throw Error('recipe encode');s=s.slice(0,i)+`        MeasureRecipe::AnnularDrill { diameter, wall_thickness, stroke_depth, required_material } => {
            if !matches!(required_material, crate::snapshot::StockMaterial::Concrete | crate::snapshot::StockMaterial::MildSteel) { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "invalid annular material")); }
            put(out, 55, &[Cell::Integer(owner),Cell::Text(diameter),Cell::Text(wall_thickness),Cell::Text(stroke_depth),Cell::Text(required_material.key())])?;
        }
`+s.slice(i);
a='            ProcessMeasure::BandSawCurve { kerf';i=s.indexOf(a);if(i<0)throw Error('measure encode');s=s.slice(0,i)+`            ProcessMeasure::AnnularDrill { outer_radius, wall_thickness, stroke_depth, required_material, .. } => {
                if !matches!(required_material, crate::snapshot::StockMaterial::Concrete | crate::snapshot::StockMaterial::MildSteel) { return Err(ValueError::new(ValueRefusalKind::InvalidValue, "invalid annular material")); }
                put(&mut out, 56, &[Cell::Integer(measure),Cell::Real(*outer_radius),Cell::Real(*wall_thickness),Cell::Real(*stroke_depth),Cell::Text(required_material.key())])?;
            }
`+s.slice(i);
a='        "bandSawCurve" => {';i=s.indexOf(a);if(i<0)throw Error('recipe decode');s=s.slice(0,i)+`        "annularDrill" => {
            let row = rows.one(55, parent, c)?;
            let required_material = match row.text(5)? { "concrete" => crate::snapshot::StockMaterial::Concrete, "mildSteel" => crate::snapshot::StockMaterial::MildSteel, _ => return Err(ValueError::new(ValueRefusalKind::InvalidValue,"invalid annular material")) };
            MeasureRecipe::AnnularDrill { diameter:text(row,2,c)?,wall_thickness:text(row,3,c)?,stroke_depth:text(row,4,c)?,required_material }
        }
`+s.slice(i);
a='            "bandSawCurve" => {';i=s.indexOf(a);if(i<0)throw Error('measure decode');s=s.slice(0,i)+`            "annularDrill" => {
                let row = rows.one(56, measure.rowid, c)?;
                let required_material = match row.text(5)? { "concrete" => crate::snapshot::StockMaterial::Concrete, "mildSteel" => crate::snapshot::StockMaterial::MildSteel, _ => return Err(ValueError::new(ValueRefusalKind::InvalidValue,"invalid annular material")) };
                ProcessMeasure::AnnularDrill { outer_radius:scalar(row,2,&THREE,c)?,wall_thickness:scalar(row,3,&THREE,c)?,stroke_depth:scalar(row,4,&THREE,c)?,required_material,pose }
            }
`+s.slice(i);
await fs.writeFile(new URL('./annular-sql-rust.patch',import.meta.url),createPatch(file,old,s));console.log('annular native SQL staged');
