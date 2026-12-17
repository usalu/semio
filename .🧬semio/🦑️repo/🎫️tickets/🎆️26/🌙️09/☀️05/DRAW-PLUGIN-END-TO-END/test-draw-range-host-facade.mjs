import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import {Database} from 'bun:sqlite';
const stage=Bun.argv[3]??'.cache/drhost',fast=stage==='.cache/drfast';
const base=stage+'/tree/',meta=JSON.parse(readFileSync(stage+'/stage.json','utf8')),p=Object.keys(meta.bases).find(x=>x.includes('ShellHost/🌳️tree-range'));
const source=readFileSync(base+p,'utf8'),gate=readFileSync('.cache/drgm/tree/🧰️framework/🔨️modules/🖱️ui/🎬️action/🌳️tree-range/🟦️.ts','utf8');
const tr=new Bun.Transpiler({loader:'ts'});const gateJs=tr.transformSync(gate).replaceAll('export ','');const createGate=new Function(gateJs+';return createTreeRangeCommitGate')();
const js=tr.transformSync(source).replace(/^import[^;]+;\s*/m,'').replaceAll('export ','');const create=new Function('createTreeRangeCommitGate',js+';return createBrowserActorTreeRangeV1')(createGate);
const fixture=JSON.parse(readFileSync(process.argv[2],'utf8')),observed=[];
for(const {id} of fixture.cases){
 let surface={getState:()=>({surface:'surface'})}, identity={},actions={}, actor={identity,actions,activationGeneration:'activation',verifiedSurfaceId:'verified',sessionInstanceId:7,windows:new Map(),panels:new Map([['panel',surface]])};
 let current={runtimeKey:'runtime',instanceId:7,retained:actor},rev='a'.repeat(64),exp=4,sel=2,events=[],wait=Promise.withResolvers(),commitWait=Promise.withResolvers(),commitStarted=Promise.withResolvers(),saved,captures=0,probes=0,scopeReads=0;
 let cap={revision:()=>{scopeReads++;return {documentRevision:rev,selectionRevision:sel}},prepare:(_o,_s,r,signal)=>{saved=r;events.push('prepare');assert.equal(r.anchor,'a');assert.equal(r.focus,'b');assert.equal(r.expansion.closed,false);return wait.promise},commit:async(_o,_s,_r,signal)=>{events.push('commit');if(id==='commit_cancel'){commitStarted.resolve();await commitWait.promise;if(signal.aborted)throw Error('cancelled')}if(id==='reject')throw Error('refused')},retire:async(_o,_s,req,ready)=>{events.push('retire');assert.equal(req,saved);assert.ok(ready)},fail:()=>events.push('fail')};
 let opts={owner:current,surfaceKey:'panel',bodyKey:'body',disclosure:{expansionRevisionFor:(key)=>{assert.equal(key,'body');probes++;return exp},captureExpansion:(key)=>{captures++;assert.equal(key,'body');return {revision:exp,open:{closed:false}}}},current:()=>current,capability:cap};
 assert.equal(create({...opts,capability:undefined}),undefined);
 let host=create(opts),loc={surface:'surface',bodyKey:'body',treeKey:'tree'};assert.equal(host.select(loc,'a',false),false);if(fast)assert.deepEqual([captures,probes,scopeReads],[0,0,0]);assert.equal(host.select(loc,'b',true),true);
 if(id==='dispose')host.dispose();if(id==='revision')exp++;if(id==='owner')current={...current,retained:{...actor,actions:{}}};
 wait.resolve({kind:'ready',version:1,requestId:saved.requestId+(id==='foreign'?1:0),scope:saved.scope,candidate:'candidate',targetCount:2});
 if(id==='commit_cancel'){await commitStarted.promise;host.dispose();commitWait.resolve();}
 await host.drained();if(fast){assert.equal(captures,1);assert.equal(probes,scopeReads);assert(probes>=1&&probes<=2);}let result=events.includes('retire')?'retire':events.includes('commit')?'commit':'none';observed.push({id,result});assert.equal(result,fixture.cases.find(x=>x.id===id).expected);if(id==='reject')assert.equal(events.filter(x=>x==='retire').length,1);
}
const db=new Database(':memory:');try{let q=db.query("select count(*) as mismatches from json_each(?) a join json_each(?) b on json_extract(a.value,'$.id')=json_extract(b.value,'$.id') where json_extract(a.value,'$.expected')!=json_extract(b.value,'$.result')");assert.equal(q.get(JSON.stringify(fixture.cases),JSON.stringify(observed)).mismatches,0)}finally{db.close()};console.log(JSON.stringify({passed:observed.length,oracle:'SQLite',verifiedDisclosureCaptures:fast?'zero plain, one range':undefined}));
