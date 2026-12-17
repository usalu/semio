import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const base='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/';let patches=[];
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};async function edit(p,f,root=base){let s=await fs.readFile(root+p,'utf8');patches.push(createPatch(p,s,f(s)));}
await edit('🧬️schema/📸️snapshot/📐️document-records/🦀️.rs',s=>{
 s=rep(s,'    /// 🔥 A directed straight through cut with its installed nozzle and process.','    /// 🧱️ Places a declared material box at its lower corner while retaining the existing piece.\n    PlaceMember { width:f64, depth:f64, height:f64, material:StockMaterial, pose:Pose },\n    /// 🔥 A directed straight through cut with its installed nozzle and process.');
 s=rep(s,'            ProcessMeasure::ThroughProfile { .. } => "throughProfile",','            ProcessMeasure::ThroughProfile { .. } => "throughProfile",\n            ProcessMeasure::PlaceMember { .. } => "placeMember",');return rep(s,' | ProcessMeasure::ThroughProfile { pose, .. } => pose,',' | ProcessMeasure::ThroughProfile { pose, .. } | ProcessMeasure::PlaceMember { pose, .. } => pose,');
});
await edit('🧬️schema/💡️inferences/🦀️.rs',s=>rep(s,' | ProcessMeasure::ThroughProfile { pose, .. } => pose,',' | ProcessMeasure::ThroughProfile { pose, .. } | ProcessMeasure::PlaceMember { pose, .. } => pose,'));
await edit('🔨️modules/🏠️host/🧰️owned/📏️envelope/🦀️.rs',s=>rep(s,' | ProcessMeasure::ThroughProfile { .. } => Ok(0),',' | ProcessMeasure::ThroughProfile { .. } | ProcessMeasure::PlaceMember { .. } => Ok(0),'),base.replace('/🏅️standards/🔖️1/🪆️subsets/✳️any/','/'));
await fs.writeFile(new URL('./member-model.patch',import.meta.url),patches.join(''));console.log('member model staged');
