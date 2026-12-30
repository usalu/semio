import {readFile} from 'node:fs/promises';
import Ajv from 'ajv';
const dir='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/';
const schema=JSON.parse(await readFile(dir+'door-media-owner.schema.json','utf8'));
const data=JSON.parse(await readFile(dir+'door-media-owner.fixture.json','utf8'));
const validate=new Ajv({strict:false}).compile(schema);
if(!validate(data))throw Error(JSON.stringify(validate.errors));
for(const c of data.cases){
 let owner='none', stopped=false, valid=false, published=0, terminal=false;
 for(const a of c.steps){
  if(a==='starve')continue;
  if(a==='duplicate'&&owner==='none'&&!stopped)owner='read';
  else if(a==='stage'&&owner==='read'&&!stopped)owner='staging';
  else if(a==='source'&&owner==='staging'&&!stopped)owner='source';
  else if(a==='proof'&&owner==='source'&&!stopped)valid=true;
  else if((a==='invalid'||a==='replace'||a==='cancel')&&!terminal){stopped=true;valid=false;}
  else if(a==='emit'&&owner==='source'&&!stopped&&valid)published++;
  else if(a==='return'&&stopped&&['read','staging','source'].includes(owner))owner='returned';
  else if(a==='retire'&&stopped&&(owner==='none'||owner==='returned')){owner='none';terminal=true;}
 }
 if(published!==c.published||terminal!==c.terminal)throw Error(c.name);
}
console.log('Ajv and independent state oracle verified',data.cases.length,'abstract custody scenarios; no native execution.');
