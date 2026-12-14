/** 🚰️ Contract: the drain step equals an independent Python oracle on every vector and on 300 seeded random states, a drain is bounded by drainMaximumSeconds, and its state round-trips on disk.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {validateJsonSchemaSubset} from "../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";
import {NATIVE_IMAGE_DRAIN_V1,nativeImageDrainSpillsV1,nativeImageDrainStepV1,readNativeImageDrainV1,writeNativeImageDrainV1} from "../🟦️.ts";

const here=dirname(fileURLToPath(import.meta.url)),schemaPath=join(here,"..","🧬️schema","🔣️.json");
type Input=Parameters<typeof nativeImageDrainStepV1>[0];
const oracle=(states:readonly Input[]):unknown=>{const run=spawnSync("python3",["-I",join(here,"🐍️.py"),schemaPath],{input:JSON.stringify(states),encoding:"utf8"});if(run.status!==0)throw Error("Python drain oracle failed: "+run.stderr);return JSON.parse(run.stdout);};

test("every vector validates, matches the step and the independent Python oracle",()=>{
 for(const row of fixture.vectors)expect(validateJsonSchemaSubset({definitions:schema.definitions,$ref:"#/definitions/Vector"},row),row.name).toEqual([]);
 fixture.vectors.forEach(row=>expect(nativeImageDrainStepV1(row.input as Input) as unknown,row.name).toBe(row.expect));
 expect(oracle(fixture.vectors.map(row=>row.input as Input))).toEqual(fixture.vectors.map(row=>row.expect));
});
test("300 seeded random states agree with the oracle and a drain never outlives its bound",()=>{
 let seed=77;const next=(limit:number)=>{seed=(seed*1103515245+12345)&0x7fffffff;return(seed>>8)%limit;},now=10**9,states:Input[]=[];
 for(let round=0;round<300;round++)states.push({state:next(4)===0?null:{phase:next(3)===0?"cooldown":"draining",sinceMs:now-next(2000)*1000},nowMs:now,wantsGrow:next(2)===0,running:next(2)===0});
 const answers=oracle(states) as string[];
 states.forEach((state,index)=>{const answer=nativeImageDrainStepV1(state);expect(answer as unknown).toBe(answers[index]);if(state.state?.phase==="draining"&&state.wantsGrow&&state.running&&now-state.state.sinceMs>NATIVE_IMAGE_DRAIN_V1.drainMaximumSeconds*1000)expect(answer).toBe("give-up");});
});
test("the drain state round-trips on disk and spills while it stands",()=>{
 const directory=mkdtempSync(join(tmpdir(),"drain-"));
 try{
  expect(readNativeImageDrainV1(directory)).toBeNull();expect(nativeImageDrainSpillsV1(null)).toBe(false);
  writeNativeImageDrainV1(directory,{phase:"draining",sinceMs:5});expect(readNativeImageDrainV1(directory)).toEqual({phase:"draining",sinceMs:5});expect(nativeImageDrainSpillsV1(readNativeImageDrainV1(directory))).toBe(true);
  writeNativeImageDrainV1(directory,null);expect(readNativeImageDrainV1(directory)).toBeNull();
 }finally{rmSync(directory,{recursive:true,force:true});}
});

/** 🚪️ While a drain or its cooldown stands the pool hands out no home lane at all: idle home lanes are unavailable and a lane whose image resolves to home is released and retried, so every new lease goes to a shard. */
test("the pool spills every acquisition while the drain stands",()=>{
 const{readFileSync}=require("node:fs"),source=readFileSync(new URL("../../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts",import.meta.url),"utf8") as string;
 expect(source).toContain('nativeImageDrainSpillsV1(readNativeImageDrainV1(lanePorts.directory)))for(const lane of homeRows)');
 expect(source).toContain('image.kind==="home"&&lanePorts!==undefined&&nativeImageDrainSpillsV1(');
});
