import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🧪️tests/🔧️capability-recipes/🧩️law/🦀️.rs';let old=await fs.readFile(file,'utf8'),s=old;
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};
s=rep(s,'if matches!(capability.recipe, MeasureRecipe::ShearSheet { .. }) { [1.0, 0.6, 0.005] }','if matches!(capability.recipe, MeasureRecipe::BandSawCurve { .. }) { [0.08, 0.08, 0.02] } else if matches!(capability.recipe, MeasureRecipe::ShearSheet { .. }) { [1.0, 0.6, 0.005] }');
s=rep(s,'let material = match &capability.recipe {','let material = match &capability.recipe { MeasureRecipe::BandSawCurve { .. } => Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Timber),');
s=rep(s,'let measure = if matches!(&capability.recipe, MeasureRecipe::RoutedPass { .. }) {',`let measure = if matches!(&capability.recipe, MeasureRecipe::BandSawCurve { .. }) {
                    let mut measure = measure_for_capability(capability, Some([0.04, 0.02, 0.01]));
                    let ProcessMeasure::BandSawCurve { path, .. } = &mut measure else { unreachable!() };
                    *path = [[0.0,0.0],[0.07071067811865475-0.08,0.07071067811865475-0.06],[-0.02,0.02]];
                    measure
                } else if matches!(&capability.recipe, MeasureRecipe::RoutedPass { .. }) {`);
await fs.writeFile(new URL('./band-law.patch',import.meta.url),createPatch(file,old,s));console.log('pure capability law staged');
