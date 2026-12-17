import fs from 'node:fs/promises';
import { createPatch } from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const base = '/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/';
const out = new URL('./band-model.patch', import.meta.url);
const rep = (s,a,b) => { if (s.split(a).length !== 2) throw Error('anchor: '+a); return s.replace(a,b); };
let patches=[];
async function edit(path, fn) {let old=await fs.readFile(base+path,'utf8'), next=fn(old); patches.push(createPatch(path,old,next));}
await edit('🧬️schema/📸️snapshot/📐️document-records/🦀️.rs', s => {
 s=rep(s,'    /// 🛤️ A vertical flat-end cutter following two authored planar endpoints on the stock top.', '    /// 🪚️ A band blade following three authored points on the stock top.\n    BandSawCurve { kerf: f64, blade_width: f64, minimum_radius: f64, throat_depth: f64, max_cut_height: f64, path: [[f64; 2]; 3], pose: Pose },\n    /// 🛤️ A vertical flat-end cutter following two authored planar endpoints on the stock top.');
 s=rep(s,'            ProcessMeasure::AirBend { .. } => "airBend",','            ProcessMeasure::AirBend { .. } => "airBend",\n            ProcessMeasure::BandSawCurve { .. } => "bandSawCurve",');
 return rep(s,' | ProcessMeasure::AirBend { pose, .. } => pose,',' | ProcessMeasure::AirBend { pose, .. } | ProcessMeasure::BandSawCurve { pose, .. } => pose,');
});
await edit('🧬️schema/📸️snapshot/🪚️machines-and-catalogs/🦀️.rs', s => {
 s=rep(s,'    /// 🛤️ A vertical end mill following an explicitly authored planar route.','    /// 🪚️ Blade and saw capacity parameter ids for a three-point contour.\n    BandSawCurve { kerf: String, blade_width: String, minimum_radius: String, throat_depth: String, max_cut_height: String },\n    /// 🛤️ A vertical end mill following an explicitly authored planar route.');
 let i=s.indexOf('            Self::AirBend {',s.indexOf('pub fn parameter_requirements'));let end=s.indexOf('\n',i);if(i<0)throw Error('recipe requirements');
 s=s.slice(0,end+1)+'            Self::BandSawCurve { kerf, blade_width, minimum_radius, throat_depth, max_cut_height } => vec![(kerf, Length), (blade_width, Length), (minimum_radius, Length), (throat_depth, Length), (max_cut_height, Length)],\n'+s.slice(end+1);return s;
});
await edit('🧬️schema/💡️inferences/🦀️.rs', s => {
 let i=s.indexOf('        MeasureRecipe::AirBend {',s.indexOf('fn measure_for_capability'));let end=s.indexOf('\n',i);if(i<0)throw Error('builder');
 s=s.slice(0,end+1)+'        MeasureRecipe::BandSawCurve { kerf, blade_width, minimum_radius, throat_depth, max_cut_height } => ProcessMeasure::BandSawCurve { kerf: value(kerf), blade_width: value(blade_width), minimum_radius: value(minimum_radius), throat_depth: value(throat_depth), max_cut_height: value(max_cut_height), path: [[0.0; 2]; 3], pose: Pose::default() },\n'+s.slice(end+1);
 return rep(s,' | ProcessMeasure::AirBend { pose, .. } => pose,',' | ProcessMeasure::AirBend { pose, .. } | ProcessMeasure::BandSawCurve { pose, .. } => pose,');
});
await fs.writeFile(out, patches.join('')); console.log('staged',patches.length,'files');
