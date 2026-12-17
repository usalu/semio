import { readFile } from 'node:fs/promises';
import { strict as assert } from 'node:assert';
const root = '/Users/ueli/.lv/o/3f08/c/119fdbd10e38';
const actor = '🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🟦️.ts';
const driver = '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts';
const script = await readFile(new URL('./isolated-paid-wake.guarded.mjs', import.meta.url), 'utf8');
const edits = JSON.parse(script.match(/^const edits = (.*);$/m)[1]);
async function staged(path){let source=await readFile(root+'/'+path,'utf8');for(const [file,before,after] of edits)if(file===path){assert.equal(source.split(before).length,2);source=source.replace(before,after)}return source}
function runner(source){
 const method=source.split('\n').find(line=>line.startsWith(' async step(jobs:OriginalGuestJobs'));
 assert.ok(method);
 const js=method.replace(/^ async step\(jobs:OriginalGuestJobs,job:bigint,control:OriginalJobControl=\{\}\):Promise<\{[^}]+\}>/, ' async step(jobs,job,control={})').replaceAll(' as const','').replaceAll('outcome!','outcome');
 return Function('optionValue', 'return class { constructor(call,collect){this.call=call;this.collect=collect} async #request(fn){return fn({})} async #collect(jobs,job,outcome,control){return this.collect(jobs,job,outcome,control)} '+js+' }')(x=>x);
}
const original=await readFile(root+'/'+actor,'utf8');const Candidate=runner(await staged(actor));const Baseline=runner(original);
const receipt=(work,outcome)=>({workUnitsSpent:BigInt(work),spent:{copiedItems:0n,copiedBytes:0n,retainedCapacityBytes:0n,releasedBytes:0n},outcome});
const jobs=call=>({stepJob:async()=>call});
const collect=async()=>new Uint8Array([9]);
assert.equal((await new Baseline(null,collect).step(jobs(receipt(1,undefined)),1n)).paidWork,undefined,'baseline demonstrates missing wake');
assert.equal((await new Candidate(null,collect).step(jobs(receipt(0,undefined)),1n)).paidWork,undefined);
assert.equal((await new Candidate(null,collect).step(jobs(receipt(1,undefined)),1n)).paidWork,true);
const neutral = JSON.parse(await readFile(new URL('./isolated-paid-wake-cases.json', import.meta.url), 'utf8'));
for (const row of neutral.cases) {
  const spent = Object.fromEntries(Object.entries(row.spent).map(([field, amount]) => [field, BigInt(amount)]));
  const result = await new Candidate(null, collect).step(jobs({spent, workUnitsSpent: BigInt(row.workUnitsSpent)}), 1n);
  assert.equal(result.paidWork === true, row.paidWork, row.name);
}

const done={state:'done',byteLength:1n};
assert.deepEqual(await new Candidate(null,collect).step(jobs(receipt(1,done)),1n),{status:'done',value:new Uint8Array([9]),paidWork:true});
const held=new Map();let calls=0;const interrupted=new Candidate(null,async()=>{if(++calls===1)throw Error('interrupted');return new Uint8Array([9])});
await assert.rejects(interrupted.step(jobs(receipt(1,done)),2n,{held}),/interrupted/);
assert.equal(held.get(2n).paidWork,true);assert.equal((await interrupted.step(jobs(receipt(0,undefined)),2n,{held})).paidWork,true);
const before=await readFile(root+'/'+driver,'utf8'),after=await staged(driver);
assert.ok(!before.includes('paid.value ||= last.paidWork === true'));
const inLane=after.indexOf('paid.value ||= last.paidWork === true'),release=after.indexOf('}, ISOLATED_JOB_STEP_LANE);',inLane),drain=after.indexOf('if (paid.value && live()) await turns.drainTypedOperations(instanceId);',release),terminal=after.indexOf('if (outcome.status !== "running")',release);
assert.ok(inLane>=0&&release>inLane&&drain>release&&terminal>drain,'one drain after lane release and before terminal handoff');
console.log('PASS source-derived baseline red; staged paid receipt, held retry, terminal hint and lane ordering green');
