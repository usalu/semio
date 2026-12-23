/** 🔐️ Contract: a build gives up a local admission wait only when another build can wait for its unit locks; alone in its lane it keeps waiting and says so. Vectors are shared with the Rust scheduler and derived by an independent Python oracle.
 * @see ./🔣️.json
 * @see ./🐍️.py */
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {ADMISSION_BOUNDS_V1,unitLocksSharedV1} from "../../🔁️tempfail/🟦️.ts";
import {awaitCompileAdmissionV1} from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/⏳️admit/🟦️.ts";
import {settleRefusedUnitV1} from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔁️refused-unit/🟦️.ts";
import {acquireSlotV1} from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock/🟦️.ts";
import fixture from "./🔣️.json";

const oracle=(()=>{const done=Bun.spawnSync([requireTestToolV1("python"),"-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {cases:boolean[];waits:boolean[]};})();
const alone=fixture.cases[0]!.environment,shared=fixture.cases[1]!.environment;

test("the oracle agrees with the stored vectors",()=>{
 expect(oracle.cases).toEqual(fixture.cases.map(row=>row.waiterPossible));
 expect(oracle.waits).toEqual(fixture.waits.map(row=>row.givesUp));
 expect(fixture.boundSeconds*1000).toBe(ADMISSION_BOUNDS_V1.tempfailMilliseconds);
});

test("only a private lane is alone on its unit locks",()=>{
 for(const row of fixture.cases)expect(unitLocksSharedV1(row.environment),row.name).toBe(row.waiterPossible);
});

const slotWait=async(environment:Readonly<Record<string,string>>)=>{
 const root=mkdtempSync(join(tmpdir(),"unit-locks-")),held=await acquireSlotV1(root,1,{since:Date.now()-1000}),said:string[]=[];
 const release=setTimeout(()=>held?.release(),600);
 try{
  const outcome=await awaitCompileAdmissionV1({root,slots:1,crate:"unit",since:Date.now(),environment,facts:undefined,alone:false,report:text=>said.push(text),event:()=>{},bounds:{slotMaximumWaitMilliseconds:20_000,tempfailMilliseconds:200,noticeMilliseconds:100}});
  outcome.slot?.release();return{outcome,said:said.join("\n")};
 }finally{clearTimeout(release);held?.release();rmSync(root,{recursive:true,force:true});}
};

test("alone: the slot wait passes the bound, says so in both languages and takes the slot",async()=>{
 const {outcome,said}=await slotWait(alone);
 expect(outcome.tempfail).toBe(false);expect(outcome.slot).toBeDefined();
 expect(said).toContain("keeps waiting");expect(said).toContain("wartet weiter");
});

test("another build can wait for the unit locks: the slot wait gives up at the bound",async()=>{
 const {outcome}=await slotWait(shared);
 expect(outcome.tempfail).toBe(true);expect(outcome.slot).toBeUndefined();
});

const refused=async(environment:Readonly<Record<string,string>>)=>{
 let clock=0,attempts=0;const said:string[]=[];
 const outcome=await settleRefusedUnitV1({first:{status:75},environment,attempt:async()=>({status:++attempts<20?75:0}),offload:async()=>undefined,release:()=>{},wait:async milliseconds=>{clock+=milliseconds;},pauseMilliseconds:15_000,cancelled:()=>undefined,report:text=>said.push(text),now:()=>clock});
 return{outcome,attempts,said:said.join("\n")};
};

test("alone: a refused unit is asked again past the bound until it is admitted",async()=>{
 const {outcome,attempts}=await refused(alone);
 expect(outcome.status).toBe(0);expect(attempts).toBe(20);
});

test("another build can wait for the unit locks: a refused unit gives up at the bound",async()=>{
 const {outcome,said}=await refused(shared);
 expect(outcome.status).toBe(75);expect(said).toContain(ADMISSION_BOUNDS_V1.tempfailTag);
});
