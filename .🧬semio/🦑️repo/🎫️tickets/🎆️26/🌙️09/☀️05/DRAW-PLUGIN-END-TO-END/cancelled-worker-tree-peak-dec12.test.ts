/** 🧪 Checks cancellation provenance and missing worker-tree samples. */
import {expect,test} from "bun:test";
import {createSlicePoolV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs';
const wait = (ms:number) => new Promise<void>(resolve => setTimeout(resolve,ms));
for (const sampled of [true,false]) test(`cancelled ${sampled ? "sampled" : "unsampled"} worker records only its own tree`, async () => {
 const writes:unknown[][]=[], controller=new AbortController();let started=false, observed=false, reads=0;
 const pool=createSlicePoolV1({workerUrl:new URL("file:///unused.mjs"),maximum:1,hostMegabytes:0,heartbeatMilliseconds:20,sampleMilliseconds:10,graceMilliseconds:50,
  headroom:()=>({limitBytes:Infinity,currentBytes:(reads++?9000:0)*1048576}),
  observe:async()=>{observed=true;return sampled?3072:0;},
  learned:{read:()=>0,write:(...args:unknown[])=>{writes.push(args);}},
  createWorker:()=>{started=true;return{pid:4242,on:()=>undefined,send:()=>true,terminate:async()=>0};},
  reaper:{reap:async()=>0,killNow:()=>undefined},claims:{claim:()=>undefined,release:()=>undefined}});
 const run=pool.run({root:"/tmp/cancelled-tree"},{signal:controller.signal});
 for(let i=0;!(started&&observed)&&i<300;i++)await wait(10);
 expect(started&&observed).toBe(true);await wait(20);
 controller.abort(Object.assign(new Error("cancelled"),{code:"memory-budget"}));
 await expect(run).rejects.toBeDefined();await pool.close();
 if(sampled){expect(writes).toHaveLength(1);expect(writes[0]![0]).toBe(3072);expect(writes[0]![1]).toBe("/tmp/cancelled-tree");}
 else expect(writes).toEqual([]);
});
