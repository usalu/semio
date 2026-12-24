/** 🛤️ Law: a single landing runs its slow gates (type check, Rust, suite laws, tests) side by side and still reports them in the declared order; a judging run of a batch keeps running them one after another, and the shared environment returns to its value of before.
 * @see ../../🔬️gates/🟦️.ts */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readLandPolicyV1,type LandChangesetV1} from "../../🟦️.ts";
import {landRunGatesV1,type LandGatePortsV1} from "../../🔬️gates/🟦️.ts";

const changeset:LandChangesetV1={stage:{version:1,id:"side",lane:"T1",title:"side",bases:{},deletes:[]},entries:[{path:"lib/a.ts",op:"write",base:null,after:"1".repeat(64),area:"none"}],bytes:new Map([["lib/a.ts",new TextEncoder().encode("export const a=1;\n")]])};
type Variant=Readonly<{failFast?:boolean;available?:number;later?:number;typecheck?:"fails"|"throws"|"cancels"}>;
const run=async(variant:Variant={})=>{
 const failFast=variant.failFast===true,{reserveMegabytes,megabytes}=readLandPolicyV1().gates.sideBySide,together=!failFast&&(variant.later??variant.available??1e6)>=reserveMegabytes+megabytes.typecheck+megabytes.tests;let reads=0;
 const cancel=new AbortController(),notices:string[]=[];
 const scratch=mkdtempSync(join(tmpdir(),"semio-side-by-side-")),events:string[]=[],opened=Promise.withResolvers<void>();
 try{
  mkdirSync(dirname(join(scratch,"lib/a.ts")),{recursive:true});writeFileSync(join(scratch,"lib/a.ts"),"export const a=1;\n");
  const ports:LandGatePortsV1={
   typecheck:async()=>{events.push("typecheck starts");if(together)await opened.promise;if(variant.typecheck==="cancels"){cancel.abort();throw Error("stopped");}if(variant.typecheck==="throws")throw Error("the compiler broke");events.push("typecheck ends");return {passed:variant.typecheck!=="fails",lines:["lib/a.ts: TS2322"]};},
   affected:async()=>["lib/🧪️tests/🟦️.ts"],
   tests:async()=>{events.push("tests start");opened.resolve();await Bun.sleep(100);events.push("tests end");return {passed:true,lines:[]};},
   availableMegabytes:()=>reads++===0?variant.available??1e6:variant.later??variant.available??1e6,signal:cancel.signal,
   bench:async()=>({passed:true,lines:[]}),notice:line=>{notices.push(line);},now:()=>0,...failFast?{failFast:true}:{}};
  const limits=readLandPolicyV1();
  const rows=await landRunGatesV1({root:scratch,overlay:scratch,cacheDirectory:join(scratch,"cache"),changeset,language:"en",bench:true},ports,{...limits,gates:{...limits.gates,affected:true}});
  return {rows,events,notices};
 }catch(error){return {rows:[],events:[...events],notices,error:String((error as Error).message)};}finally{rmSync(scratch,{recursive:true,force:true});}
};

const verdicts=(rows:Awaited<ReturnType<typeof run>>["rows"])=>rows.map(row=>[row.id,row.status]);

test("the slow gates of one landing overlap and are reported in the declared order",async()=>{
 const before=process.env.SEMIO_MACHINE_STATE_DIRECTORY,{rows,events}=await run();
 expect(events.indexOf("tests start")).toBeLessThan(events.indexOf("typecheck ends"));
 expect(rows.map(row=>row.id)).toEqual(["lock-sync","debug-lines","dangling-imports","limits","typecheck","rust","suite-law","tests","bench"]);
 expect(rows.find(row=>row.id==="tests")!.status).toBe("passed");
 expect(process.env.SEMIO_MACHINE_STATE_DIRECTORY).toBe(before);
});

test("with too little memory the gates run one after another, say so and reach the same verdicts",async()=>{
 const little=await run({available:8000,typecheck:"fails"}),plenty=await run({typecheck:"fails"});
 expect(little.events).toEqual(["typecheck starts","typecheck ends","tests start","tests end"]);
 expect(verdicts(little.rows)).toEqual(verdicts(plenty.rows));
 expect(little.notices.join("\n")).toContain("tests: waits for the running gates: 8000 MB available, 16384 MB needed beside them");
});

test("a gate waits when the memory shrank since the first gate started",async()=>{
 const shrunk=await run({later:5000});
 expect(shrunk.events).toEqual(["typecheck starts","typecheck ends","tests start","tests end"]);
 expect(shrunk.notices.join("\n")).toContain("tests: waits for the running gates: 5000 MB available");
});

test("a gate that throws leaves the others to finish and every gate reports its own result",async()=>{
 const {rows,events}=await run({typecheck:"throws"});
 expect(events).toContain("tests end");
 expect(rows.find(row=>row.id==="typecheck")).toMatchObject({status:"failed",detail:["the compiler broke"]});
 expect(rows.find(row=>row.id==="tests")!.status).toBe("passed");
 expect(rows.find(row=>row.id==="bench")!.status).toBe("passed");
});

test("a cancelled run returns only after every gate that started has ended",async()=>{
 const {events,error}=await run({typecheck:"cancels"});
 expect(error).toBeDefined();
 expect(events).toContain("tests end");
});

test("a fail-fast judging run keeps the gates one after another",async()=>{
 expect((await run({failFast:true})).events).toEqual(["typecheck starts","typecheck ends","tests start","tests end"]);
});
