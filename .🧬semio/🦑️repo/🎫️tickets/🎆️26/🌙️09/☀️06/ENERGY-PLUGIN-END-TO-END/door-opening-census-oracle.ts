import {readFile} from 'node:fs/promises';import Ajv from 'ajv';import {Database} from 'bun:sqlite';
const dir='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/';
const schema=JSON.parse(await readFile(dir+'door-opening-census.schema.json','utf8')),fixture=JSON.parse(await readFile(dir+'door-opening-census.fixture.json','utf8'));
const check=new Ajv({strict:false}).compile(schema);if(!check(fixture))throw Error(JSON.stringify(check.errors));
for(const c of fixture.cases){
 const db=new Database(':memory:');db.run('create table hosts(id integer)');db.run('create table openings(door integer, rank integer, host integer)');for(const h of c.hosts)db.run('insert into hosts values(?)',[h]);for(const [kind,rows] of [[0,c.windows],[1,c.doors]] as any)rows.forEach((v:number,i:number)=>db.run('insert into openings values(?,?,?)',[kind,i,v]));
 const bad=db.query('select door,rank,count(hosts.id) n from openings left join hosts on hosts.id=openings.host group by door,rank having count(hosts.id) != 1 order by door,rank limit 1').get() as any;
 if(c.expected==='complete'||c.expected==='orphan'||c.expected==='ambiguous'){
  const expected=bad?(bad.n===0?'orphan':'ambiguous'):'complete';if(expected!==c.expected||(bad&&((bad.door===1)!==c.door||bad.rank!==c.rank)))throw Error(c.name+' SQLite mismatch');
 }
 db.close();let state={phase:0,door:false,row:0,scan:0,host:0,matches:0,result:null as any,bound:false};let paid=0,reads=0,changed=false;
 function step(grant:{fuel:number,copy:number,items:number,cancelled:boolean}){
  if(changed)throw Error('changed source');
  if(grant.cancelled||grant.fuel<1||grant.copy<1||grant.items<1)return;
  if(state.phase===0){state.bound=true;state.phase=1}
  else if(state.phase===1){const openings=state.door?c.doors:c.windows;if(state.row===openings.length){if(state.door)state.result='complete';else{state.door=true;state.row=0}}else{state.host=openings[state.row];reads++;state.scan=0;state.matches=0;state.phase=2}}
  else if(state.scan===c.hosts.length){if(state.matches===0)state.result='orphan';else{state.row++;state.phase=1}}
  else{reads++;if(c.hosts[state.scan]===state.host&&++state.matches>1)state.result='ambiguous';state.scan++}
  paid++;
 }
 for(let turns=0;turns<1000&&state.result===null;turns++){
  const before=JSON.stringify(state),observed=reads;
  for(const denial of [{fuel:0,copy:1,items:1,cancelled:false},{fuel:1,copy:0,items:1,cancelled:false},{fuel:1,copy:1,items:0,cancelled:false},{fuel:1,copy:1,items:1,cancelled:true}]){step(denial);if(JSON.stringify(state)!==before||reads!==observed)throw Error(c.name+' denied turn mutated state');}
  if(c.cancelAt===paid){step({fuel:1,copy:1,items:1,cancelled:true});state.result='cancelled';break}
  if(c.replaceAt===paid){changed=true;try{step({fuel:1,copy:1,items:1,cancelled:false});throw Error('replacement accepted')}catch(error){if((error as Error).message!=='changed source')throw error}state.result='changed';break}
  step({fuel:1,copy:1,items:1,cancelled:false});
 }
 if(state.result!==c.expected)throw Error(c.name+' reference mismatch');if((state.result==='orphan'||state.result==='ambiguous')&&(state.door!==c.door||state.row!==c.rank))throw Error(c.name+' identity mismatch');
}
console.log('Ajv, SQLite and bounded reference census checked',fixture.cases.length,'cases; no Rust executed.');
