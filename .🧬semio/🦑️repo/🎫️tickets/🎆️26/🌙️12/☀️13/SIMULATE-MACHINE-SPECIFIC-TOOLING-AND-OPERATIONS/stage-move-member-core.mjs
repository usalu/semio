import fs from 'node:fs/promises';import {createPatch} from 'diff';const root='/Users/ueli/Documents/semio/',name='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📐️document-records/🦀️.rs',rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};let old=await fs.readFile(root+name,'utf8'),s=old;
let a='    /// 🧱️ Places a declared material box at its lower corner while retaining the existing piece.';s=rep(s,a,'    /// ↔️ Translates one live member along world axes.\n    MoveMember { offset:[f64;3] },\n'+a);
a='            ProcessMeasure::PlaceMember { .. } => "placeMember",';s=rep(s,a,a+'\n            ProcessMeasure::MoveMember { .. } => "moveMember",');
s=rep(s,'pub fn pose(&self) -> &Pose {','pub fn pose(&self) -> Option<&Pose> {');
a=' | ProcessMeasure::TwistDrill { pose, .. } => pose,';s=rep(s,a,' | ProcessMeasure::TwistDrill { pose, .. } => Some(pose),\n            ProcessMeasure::MoveMember { .. } => None,');
await fs.writeFile(new URL('./move-member-core.patch',import.meta.url),createPatch(name,old,s));console.log('Staged move member model');
