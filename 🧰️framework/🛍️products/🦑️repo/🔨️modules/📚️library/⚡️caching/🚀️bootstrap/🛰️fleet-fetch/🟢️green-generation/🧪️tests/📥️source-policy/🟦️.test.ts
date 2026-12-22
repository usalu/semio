import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {DatabaseSync} from 'node:sqlite';
import {greenInstallSourcePolicyV1,runGreenInstallSourceV1} from '../../🟦️.ts';

const fixture=JSON.parse(await readFile(new URL('./🔣️.json',import.meta.url),'utf8'));
test('closed source modes match the neutral cases and independent SQLite projection',()=>{
 const db=new DatabaseSync(':memory:');
 const query=db.prepare("SELECT ? IN ('green','green-only','adopt','heal') AS adopt, ? IN ('green','green-only','adopt') AS wait, ?='adopt' AS waive, ? IN ('green-only','adopt') AS refuse, ? NOT IN ('green-only','adopt') AS replay");
 for(const row of fixture.cases){const expected=row.expected;assert.deepEqual(greenInstallSourcePolicyV1(row.source),expected);const sql=query.get(...Array(5).fill(row.source));assert.deepEqual(Object.fromEntries(Object.entries(sql).map(([k,v])=>[k,!!v])),expected);}
});
test('every route preserves adoption, heal and build ordering',async()=>{
 for(const row of fixture.cases){for(const state of ['adopted','build']){const events=[];const result=await runGreenInstallSourceV1(row.source,{adopt:async()=>{events.push('adopt');return {state}},heal:async x=>{events.push('heal');return x},accept:async x=>{events.push('accept');if(x.state==='build'&&row.expected.refuse)throw Error('refused');return x.state!=='build'},build:async()=>{events.push('build');return 'built'}}).catch(e=>e.message);let expected=[];if(row.expected.adopt){expected.push('adopt');if(state==='build'&&row.expected.wait)expected.push('heal');expected.push('accept')}if(!row.expected.adopt||(state==='build'&&!row.expected.refuse))expected.push('build');assert.deepEqual(events,expected,row.source+':'+state);assert.equal(result,events.includes('build')?'built':row.expected.refuse&&state==='build'?'refused':undefined);}}
});
test('callback failures never trigger fallback',async()=>{let built=false;await assert.rejects(runGreenInstallSourceV1('green',{adopt:async()=>{throw Error('stop')},heal:async x=>x,accept:async()=>true,build:async()=>{built=true}}),/stop/);assert.equal(built,false)});
test('adoption-only modes cannot build even if the acceptor returns false',async()=>{for(const source of ['adopt','green-only']){let built=false;await assert.rejects(runGreenInstallSourceV1(source,{adopt:async()=>({state:'build'}),heal:async x=>x,accept:async()=>false,build:async()=>{built=true}}),/requires a verified adoption/);assert.equal(built,false)}});
test('healing an unavailable generation can accept the verified result',async()=>{let built=false;await runGreenInstallSourceV1('green',{adopt:async()=>({state:'build'}),heal:async()=>({state:'adopted'}),accept:async a=>a.state==='adopted',build:async()=>{built=true}});assert.equal(built,false)});
