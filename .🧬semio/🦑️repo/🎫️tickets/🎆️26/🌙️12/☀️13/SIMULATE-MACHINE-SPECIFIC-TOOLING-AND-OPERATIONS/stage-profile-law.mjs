import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🧪️tests/🔧️capability-recipes/🧩️law/🦀️.rs';let old=await fs.readFile(file,'utf8'),s=old;
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};
s=rep(s,'if matches!(capability.recipe, MeasureRecipe::AnnularDrill { .. }) { [0.3, 0.2, 0.04] }','if matches!(capability.recipe, MeasureRecipe::ThroughProfile { .. }) { [0.2, 0.1, 0.01] } else if matches!(capability.recipe, MeasureRecipe::AnnularDrill { .. }) { [0.3, 0.2, 0.04] }');
s=rep(s,'let material = match &capability.recipe { MeasureRecipe::AnnularDrill','let material = match &capability.recipe { MeasureRecipe::ThroughProfile { .. } => Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::MildSteel), MeasureRecipe::AnnularDrill');
s=rep(s,'let measure = if matches!(&capability.recipe, MeasureRecipe::BandSawCurve { .. }) {',`let measure = if matches!(&capability.recipe, MeasureRecipe::ThroughProfile { .. }) {
                    let mut measure = measure_for_capability(capability, Some([-width / 2.0,0.0,height / 2.0]));
                    let ProcessMeasure::ThroughProfile { path, standoff, pose, .. } = &mut measure else { unreachable!() };
                    pose.position[2] += *standoff;
                    *path = [[0.0,0.0],[width,0.0]];
                    measure
                } else if matches!(&capability.recipe, MeasureRecipe::BandSawCurve { .. }) {`);
await fs.writeFile(new URL('./profile-law.patch',import.meta.url),createPatch(file,old,s));console.log('profile capability law staged');
