import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const base='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/';let patches=[];
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};
async function edit(p,f){let s=await fs.readFile(base+p,'utf8');patches.push(createPatch(p,s,f(s)));}
await edit('✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs',s=>{
 for(let result of ['None','false']){let a='    if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::AirBend { .. })';let i=s.indexOf(a);if(result==='false')i=s.indexOf(a,i+1);if(i<0)throw Error('arming');let line='    if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BandSawCurve { .. }) && snapshot.stock_payload.material != Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Timber) { return '+result+'; }\n';s=s.slice(0,i)+line+s.slice(i);}
 s=rep(s,'MeasureRecipe::RoutedPass { .. } | semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::VibrateConcrete { .. })','MeasureRecipe::RoutedPass { .. } | semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::VibrateConcrete { .. } | semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BandSawCurve { .. })');
 let a='        ProcessMeasure::AirBend { die_opening';let i=s.indexOf(a);if(i<0)throw Error('size');return s.slice(0,i)+'        ProcessMeasure::BandSawCurve { kerf, blade_width, minimum_radius, throat_depth, max_cut_height, .. } => if [*blade_width, *minimum_radius].into_iter().all(|value| value.is_finite() && value > 0.0) { Some([*kerf, *throat_depth, *max_cut_height]) } else { None },\n'+s.slice(i);
});
await edit('✏️editor/📌️panels/🛍️catalogue/🦀️.rs',s=>{
 s=rep(s,'        MeasureRecipe::RoutedPass { .. } if !aligned_box', '        MeasureRecipe::BandSawCurve { .. } if !aligned_box || material != Some(StockMaterial::Timber) => Some(labels.requires_timber_stock.as_str()),\n        MeasureRecipe::RoutedPass { .. } if !aligned_box');
 return rep(s,'matches!(&capability.recipe, MeasureRecipe::RoutedPass { .. } | MeasureRecipe::VibrateConcrete', 'matches!(&capability.recipe, MeasureRecipe::BandSawCurve { .. } | MeasureRecipe::RoutedPass { .. } | MeasureRecipe::VibrateConcrete');
});
await edit('✏️editor/🎮️commands/🪜️step/🦀️.rs',s=>rep(s,'if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RoutedPass { .. }) {','if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RoutedPass { .. } | semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BandSawCurve { .. }) {'));
await fs.writeFile(new URL('./band-admission.patch',import.meta.url),patches.join(''));console.log('Admission staged');
