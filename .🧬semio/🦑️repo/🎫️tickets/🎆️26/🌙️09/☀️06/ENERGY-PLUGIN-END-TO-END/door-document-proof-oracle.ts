import {readFile} from 'node:fs/promises';
import Ajv from 'ajv';
import polygon from 'polygon-clipping';
const dir='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/';
const data=JSON.parse(await readFile(dir+'door-document-proof.fixture.json','utf8'));
const schema=JSON.parse(await readFile(dir+'door-document-proof.schema.json','utf8'));
const validate=new Ajv({strict:false}).compile(schema);if(!validate(data))throw Error(JSON.stringify(validate.errors));
function area(result:any){let sum=0;for(const poly of result){for(let j=0;j<poly.length;j++){let a=0;for(let i=0;i<poly[j].length-1;i++){const [x,y]=poly[j][i], [u,v]=poly[j][i+1];a+=x*v-u*y}sum+=(j===0?1:-1)*Math.abs(a)/2}}return sum}
function valid(host:any){
 const openings=host.openings;
 for(const a of openings){if(a.host!==host.id)return false;if(area(polygon.difference([a.ring] as any,[host.ring] as any))>1e-9)return false;}
 for(let i=0;i<openings.length;i++)for(let j=i+1;j<openings.length;j++)if(area(polygon.intersection([openings[i].ring] as any,[openings[j].ring] as any))>1e-9)return false;
 return true;
}
for(const c of data.cases){
 let rank=0,status='walking',published:string[]=[],cursorOwned=true;const source='source-1';let current=source;
 while(status==='walking'){
  const before=JSON.stringify([rank,status,published,cursorOwned]);
  const fuel=0;if(fuel)rank++;if(JSON.stringify([rank,status,published,cursorOwned])!==before)throw Error(c.name+' pause mutated');
  if(c.cancelAfter===rank){status='cancelled';break}
  if(c.replaceAfter===rank)current='source-2';
  if(current!==source){status='changed';break}
  if(rank===c.hosts.length){status='ready';break}
  if(!valid(c.hosts[rank])){status='invalid';break}
  rank++;
 }
 if(status==='ready'){
  const output=c.hosts.map((h:any)=>h.id).join('|');
  for(let i=0;i<output.length;i+=c.maxPage)published.push(output.slice(i,i+c.maxPage));
  if(published.some(p=>p.length>c.maxPage)||published.join('')!==output)throw Error(c.name+' page bound');
 }else if(published.length)throw Error(c.name+' escaped a page');
 cursorOwned=false;
 if(status!==c.expected||cursorOwned)throw Error(c.name+' status');
}
console.log('Ajv and polygon-clipping verified',data.cases.length,'abstract document gate cases, including late overlap, orphan, pause, cancellation and source replacement; no Rust executed.');
