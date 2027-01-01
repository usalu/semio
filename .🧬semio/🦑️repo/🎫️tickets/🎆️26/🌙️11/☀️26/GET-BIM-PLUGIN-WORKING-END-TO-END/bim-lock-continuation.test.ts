import {test,expect} from 'bun:test';
import {Database} from 'bun:sqlite';
import {runBimLockContinuationV1,withBimContinuationLeaseV1,publishBimContinuationSelectionV1} from './bim-lock-continuation.ts';
import {mkdtemp,readFile,rm,writeFile} from 'node:fs/promises';
import {join} from 'node:path';
import vectors from './bim-lock-continuation.vectors.json';
for(const row of vectors.cases)test(row.name,async()=>{
 let calls:string[]=[];const signal=new AbortController().signal;
 const input={watcher:row.watcher,anchorPin:'a'.repeat(64),signal};
 const ports={selection:async()=>({pin:'9'.repeat(64),runnerPin:'b'.repeat(64)}),state:async()=>row.state,anchor:async()=>({pin:'a'.repeat(64),sourceCut:'c'.repeat(64),planPin:'d'.repeat(64),closure:'e'.repeat(64)}),runnerPin:async()=>row.runnerChanged?'f'.repeat(64):'b'.repeat(64),report:async()=>row.report==='missing'?undefined:{pin:'1'.repeat(64),reviewPin:'2'.repeat(64),accepted:row.report==='accepted'},wait:async()=>{calls.push('wait')},source:async()=>{calls.push('source');return '3'.repeat(64)},artifacts:async()=>{calls.push('artifacts')}};
 if(row.error)await expect(runBimLockContinuationV1(input,ports)).rejects.toThrow(row.error);else await runBimLockContinuationV1(input,ports);
 expect(calls).toEqual(row.calls);
 using db=new Database(':memory:');const r=db.query("select ?1 = 'finished' and ?2 = 0 and ?3 = 'accepted' and ?4 = 0 as eligible").get(row.state.state,row.state.exitCode??-1,row.report,Number(Boolean(row.runnerChanged))) as {eligible:number};
 expect(Boolean(r.eligible)).toBe(row.calls.includes('source'));
});

test('only one continuation owns the lease and a failed owner releases it',async()=>{
 const dir=await mkdtemp(join(import.meta.dir,'🗑️generated','lc-')),lock=join(dir,'owner');let release!:()=>void;
 const gate=new Promise<void>(resolve=>{release=resolve});
 const first=withBimContinuationLeaseV1(lock,async()=>{await gate});
 await new Promise(resolve=>setTimeout(resolve,10));
 await expect(withBimContinuationLeaseV1(lock,async()=>{})).rejects.toThrow();
 release();await first;
 await expect(withBimContinuationLeaseV1(lock,async()=>{throw Error('failure')})).rejects.toThrow('failure');
 await withBimContinuationLeaseV1(lock,async()=>{});await rm(dir,{recursive:true,force:true});
});
test('cancellation while waiting never launches a stage',async()=>{
 const controller=new AbortController(),calls:string[]=[];
 const run=runBimLockContinuationV1({watcher:'20261231T161052548Z-55134-vdpc9z',anchorPin:'a'.repeat(64),signal:controller.signal},{
  selection:async()=>({pin:'9'.repeat(64),runnerPin:'b'.repeat(64)}),state:async()=>({state:'running'}),anchor:async()=>({pin:'a'.repeat(64),sourceCut:'c'.repeat(64),planPin:'d'.repeat(64),closure:'e'.repeat(64)}),runnerPin:async()=> 'b'.repeat(64),report:async()=>undefined,
  wait:async()=>{controller.abort()},source:async()=>{calls.push('source');return '3'.repeat(64)},artifacts:async()=>{calls.push('artifacts')},
 });
 await expect(run).rejects.toThrow();expect(calls).toEqual([]);
});

test('failed source stage and changed selection never start artifacts',async()=>{
 for(const mode of ['failure','changed']){
  const calls:string[]=[];let reads=0;
  const run=runBimLockContinuationV1({watcher:'20261231T161052548Z-55134-vdpc9z',anchorPin:'a'.repeat(64),signal:new AbortController().signal},{
   selection:async()=>({pin:'9'.repeat(64),runnerPin:'b'.repeat(64)}),state:async()=>({state:'finished',exitCode:0}),anchor:async()=>({pin:'a'.repeat(64),sourceCut:'c'.repeat(64),planPin:'d'.repeat(64),closure:'e'.repeat(64)}),
   runnerPin:async()=>mode==='changed'&&++reads===2?'f'.repeat(64):'b'.repeat(64),report:async()=>({pin:'1'.repeat(64),reviewPin:'2'.repeat(64),accepted:true}),wait:async()=>{},
   source:async()=>{calls.push('source');if(mode==='failure')throw Error('source failed');return '3'.repeat(64)},artifacts:async()=>{calls.push('artifacts')},
  });
  await expect(run).rejects.toThrow();expect(calls).toEqual(['source']);
 }
});
test('a running watcher proceeds once only after completion',async()=>{
 let count=0;const calls:string[]=[];
 await runBimLockContinuationV1({watcher:'20261231T161052548Z-55134-vdpc9z',anchorPin:'a'.repeat(64),signal:new AbortController().signal},{
  selection:async()=>({pin:'9'.repeat(64),runnerPin:'b'.repeat(64)}),state:async()=>++count===1?{state:'running'}:{state:'finished',exitCode:0},anchor:async()=>({pin:'a'.repeat(64),sourceCut:'c'.repeat(64),planPin:'d'.repeat(64),closure:'e'.repeat(64)}),runnerPin:async()=>'b'.repeat(64),
  report:async()=>({pin:'1'.repeat(64),reviewPin:'2'.repeat(64),accepted:true}),wait:async()=>{calls.push('wait')},source:async()=>{calls.push('source');return '3'.repeat(64)},artifacts:async()=>{calls.push('artifacts')},
 });expect(calls).toEqual(['wait','source','artifacts']);
});

test('missing selection waits and cancellation does not start stages',async()=>{
 const controller=new AbortController(),calls:string[]=[];
 const run=runBimLockContinuationV1({watcher:'20261231T161052548Z-55134-vdpc9z',anchorPin:'a'.repeat(64),signal:controller.signal},{
  state:async()=>({state:'finished',exitCode:0}),anchor:async()=>({pin:'a'.repeat(64),sourceCut:'c'.repeat(64),planPin:'d'.repeat(64),closure:'e'.repeat(64)}),selection:async()=>undefined,runnerPin:async()=>'b'.repeat(64),report:async()=>undefined,
  wait:async()=>{calls.push('wait');controller.abort()},source:async()=>{calls.push('source');return '3'.repeat(64)},artifacts:async()=>{calls.push('artifacts')},
 });await expect(run).rejects.toThrow();expect(calls).toEqual(['wait']);
});
test('malformed or replaced selection refuses execution',async()=>{
 for(const mode of ['malformed','changed']){let reads=0;const calls:string[]=[];
 const run=runBimLockContinuationV1({watcher:'20261231T161052548Z-55134-vdpc9z',anchorPin:'a'.repeat(64),signal:new AbortController().signal},{
  state:async()=>({state:'finished',exitCode:0}),anchor:async()=>({pin:'a'.repeat(64),sourceCut:'c'.repeat(64),planPin:'d'.repeat(64),closure:'e'.repeat(64)}),
  selection:async()=>({pin:mode==='changed'&&++reads>1?'8'.repeat(64):'9'.repeat(64),runnerPin:mode==='malformed'?'bad':'b'.repeat(64)}),runnerPin:async()=>'b'.repeat(64),report:async()=>undefined,
  wait:async()=>{},source:async()=>{calls.push('source');return '3'.repeat(64)},artifacts:async()=>{calls.push('artifacts')},
 });await expect(run).rejects.toThrow('selection');expect(calls).toEqual([]);
 }
});

test('coordinator selection is atomic, pinned and append-once',async()=>{
 const dir=await mkdtemp(join(import.meta.dir,'🗑️generated','ls-')),runner=join(dir,'runner'),selection=join(dir,'selection');
 try{await writeFile(runner,'first');const pin=Bun.SHA256.hash('first','hex');
  await expect(publishBimContinuationSelectionV1(selection,runner,'0'.repeat(64))).rejects.toThrow('selection');
  const attempts=await Promise.allSettled([publishBimContinuationSelectionV1(selection,runner,pin),publishBimContinuationSelectionV1(selection,runner,pin)]);
  expect(attempts.filter(x=>x.status==='fulfilled')).toHaveLength(1);
  expect(JSON.parse(await readFile(selection,'utf8'))).toEqual({schema:'semio.bim.continuation-selection/v1',runnerPin:pin});
 }finally{await rm(dir,{recursive:true,force:true})}
});

test('native completion waits for the later coordinator selection',async()=>{
 let polls=0;const calls:string[]=[];
 await runBimLockContinuationV1({watcher:'20261231T161052548Z-55134-vdpc9z',anchorPin:'a'.repeat(64),signal:new AbortController().signal},{
  state:async()=>({state:'finished',exitCode:0}),anchor:async()=>({pin:'a'.repeat(64),sourceCut:'c'.repeat(64),planPin:'d'.repeat(64),closure:'e'.repeat(64)}),
  selection:async()=>++polls===1?undefined:{pin:'9'.repeat(64),runnerPin:'b'.repeat(64)},runnerPin:async()=>'b'.repeat(64),report:async()=>({pin:'1'.repeat(64),reviewPin:'2'.repeat(64),accepted:true}),
  wait:async()=>{calls.push('wait')},source:async()=>{calls.push('source');return '3'.repeat(64)},artifacts:async()=>{calls.push('artifacts')},
 });expect(calls).toEqual(['wait','source','artifacts']);
});
