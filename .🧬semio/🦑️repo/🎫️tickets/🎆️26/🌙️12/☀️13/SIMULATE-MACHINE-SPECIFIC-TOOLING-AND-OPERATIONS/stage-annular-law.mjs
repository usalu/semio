import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🧪️tests/🔧️capability-recipes/🧩️law/🦀️.rs';let old=await fs.readFile(file,'utf8'),s=old;
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};
s=rep(s,'if matches!(capability.recipe, MeasureRecipe::BandSawCurve { .. }) { [0.08, 0.08, 0.02] }','if matches!(capability.recipe, MeasureRecipe::AnnularDrill { .. }) { [0.3, 0.2, 0.04] } else if matches!(capability.recipe, MeasureRecipe::BandSawCurve { .. }) { [0.08, 0.08, 0.02] }');
s=rep(s,'let material = match &capability.recipe { MeasureRecipe::BandSawCurve','let material = match &capability.recipe { MeasureRecipe::AnnularDrill { required_material, .. } => Some(*required_material), MeasureRecipe::BandSawCurve');
await fs.writeFile(new URL('./annular-law.patch',import.meta.url),createPatch(file,old,s));console.log('annular capability law staged');
