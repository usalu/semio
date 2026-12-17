import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const file='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧮️semantic/🦀️.rs';let old=await fs.readFile(file,'utf8'),s=old;
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};
s=rep(s,'ProcessMeasure::ThroughProfile{process','ProcessMeasure::PlaceMember{width,depth,height,material,..}=>{s.add(24)?;for value in [*width,*depth,*height]{s.float(value)?;}s.text(material.key())?;},ProcessMeasure::ThroughProfile{process');
s=rep(s,'"through-profile"=>"throughProfile",_=>tag','"through-profile"=>"throughProfile","place-member"=>"placeMember",_=>tag');
s=rep(s,'"through-profile"=>{pose(&mut s,record(field(m,9)?)?)?', '"place-member"=>{pose(&mut s,record(field(m,4)?)?)?;s.add(24)?;for id in 0..3{float(&mut s,field(m,id)?)?;}let material=en::<crate::snapshot::StockMaterial>(field(m,3)?)?;s.text(material.key())?;},"through-profile"=>{pose(&mut s,record(field(m,9)?)?)?');
await fs.writeFile(new URL('./member-semantic.patch',import.meta.url),createPatch(file,old,s));console.log('member semantic staged');
