/** 🧪 Validate neutral retained-window cases without store reads or signatures. */
import {strict as assert} from 'node:assert';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import Ajv from 'ajv';
const {validateJsonSchemaSubset}=await import(join(process.cwd(),'🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts'));
const schema=JSON.parse(readFileSync(join(import.meta.dir,'checkpoint-retained.schema.json'),'utf8'));
const fixture=JSON.parse(readFileSync(join(import.meta.dir,'checkpoint-retained-cases.json'),'utf8'));
const checkpoint=JSON.parse(readFileSync(join(import.meta.dir,'recovery-checkpoint-cases.json'),'utf8')).baseline.document;
const ajv=new Ajv({allErrors:true,strict:false}).compile(schema);
function decide(envelope:any,expected:any,cut:any):{valid:boolean;coverage:boolean}{
 const own=validateJsonSchemaSubset(schema,envelope,schema).length===0,other=Boolean(ajv(envelope));assert.equal(own,other,'schema disagreement');
 const no={valid:false,coverage:false};if(!own||envelope.checkpointSha256!==expected.checkpointSha256)return no;
 const roster=[...expected.roster].sort();
 if(new Set(roster).size!==roster.length||!roster.includes(cut.origin)||JSON.stringify(Object.keys(envelope.origins).sort())!==JSON.stringify(roster)||JSON.stringify(Object.keys(cut.heads).sort())!==JSON.stringify(roster)||JSON.stringify(Object.keys(expected.startSegments).sort())!==JSON.stringify(roster))return no;
 let count=0,total=0,coverage=true;
 for(const origin of roster){const row=envelope.origins[origin],head=cut.heads[origin],start=expected.startSegments[origin];
  if(head.kind==='empty'){if(row.kind!=='empty'||start!==null)return no;continue;}
  if(head.kind!=='head'||!Number.isSafeInteger(head.segment)||head.segment<0||!Number.isSafeInteger(start)||start<0)return no;
  if(row.kind==='unknown'){coverage=false;continue;}
  if(row.kind==='absent'){if(row.floor!==head.segment)return no;if(start!==head.segment)coverage=false;continue;}
  if(row.kind!=='retained'||row.segments[0].number!==row.floor||row.segments.at(-1).number!==head.segment-1)return no;
  for(let i=0;i<row.segments.length;i++){const item=row.segments[i];if(item.number!==row.floor+i)return no;count++;total+=item.bytes;}
  if(start<row.floor||start>head.segment)coverage=false;
 }
 return count<=128&&total<=64*1024*1024?{valid:true,coverage}:no;
}
for(const row of fixture.cases){const data=structuredClone(fixture.baseline),cut=structuredClone(checkpoint);
 for(const change of row.changes){const tokens=change.path.split('/').slice(1),key=tokens.pop();let target:any=data;for(const token of tokens)target=target[token];if(change.op==='remove')delete target[key];else if(change.op==='set')target[key]=change.value;else throw Error('fixture op');}
 for(const origin of row.addEmpty??[]){data.envelope.origins[origin]={kind:'empty'};data.expected.roster.push(origin);data.expected.startSegments[origin]=null;cut.heads[origin]={kind:'empty'};}
 assert.deepEqual(decide(data.envelope,data.expected,cut),{valid:row.valid,coverage:row.coverage},row.name);
}
for(const row of fixture.limits){const origins=Object.fromEntries(Array.from({length:row.origins},(_,i)=>[`g1-x${i}`,{kind:'empty'}]));const names=Object.keys(origins),origin=names[0];
 origins[origin]={kind:'retained',floor:0,segments:Array.from({length:row.segments},(_,number)=>({number,bytes:row.bytesPerSegment,sha256:'a'.repeat(64)}))};
 const envelope={version:1,checkpointSha256:'f'.repeat(64),origins};const heads=Object.fromEntries(names.map(name=>[name,name===origin?{kind:'head',segment:row.segments}:{kind:'empty'}]));
 const expected={checkpointSha256:'f'.repeat(64),roster:names,startSegments:Object.fromEntries(names.map(name=>[name,name===origin?0:null]))};
 assert.equal(decide(envelope,expected,{origin,heads}).valid,row.valid,row.name);
}
console.log(`${fixture.cases.length} retained-window cases and ${fixture.limits.length} budgets passed with repo validator and AJV; no store read`);
