/** 🎬️ `repo land` from end to end as a process of its own, on a small tree: merge, conflict, batch, Ctrl-C before and during the writing, rollback after a merge, and a merged text nothing judged. The merged texts are checked against `diff3`.
 * @see ./👶️land.ts @see https://www.gnu.org/software/diffutils/manual/html_node/Invoking-diff3.html */
import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import {landCheckoutV1,validateLandDocumentV1,type LandPolicyV1} from "../../🟦️.ts";
import type {LandBatchResultV1} from "../../🧺️batch/🟦️.ts";
import type {LandResultV1} from "../../🧭️flow/🟦️.ts";

const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const FILES={"lib/a.ts":"export const a=1;\n\n\n\nexport const z=1;\n","lib/b.ts":"export const b=1;\n\n\n\nexport const y=1;\n","lib/c.ts":"export const c=1;\n","lib/data.json":"{\n \"a\":1,\n \"b\":1,\n \"c\":1,\n \"d\":1,\n \"e\":1\n}\n"} as const;
type Name=keyof typeof FILES;
const MINE:Record<Name,readonly [string,string]>={"lib/a.ts":["a=1","a=2"],"lib/b.ts":["b=1","b=2"],"lib/c.ts":["c=1","c=2"],"lib/data.json":["\"a\":1","\"a\":2"]},PEER:Record<Name,readonly [string,string]>={"lib/a.ts":["z=1","z=2"],"lib/b.ts":["y=1","y=2"],"lib/c.ts":["c=1","c=3"],"lib/data.json":["\"e\":1","\"e\":2"]};
const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}]} as unknown as LandPolicyV1;
const mine=(name:Name)=>FILES[name].replace(...MINE[name]),peer=(name:Name)=>FILES[name].replace(...PEER[name]),both=(name:Name)=>peer(name).replace(...MINE[name]);
const oracle=(directory:string,name:Name):string=>{const at=(side:string,text:string)=>{const file=join(directory,"diff3-"+side);writeFileSync(file,text);return file;};return spawnSync("diff3",["-m",at("mine",mine(name)),at("base",FILES[name]),at("peer",peer(name))],{encoding:"utf8"}).stdout;};

const scratch=(run:(env:ReturnType<typeof tree>)=>Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-land-e2e-"));try{await run(tree(directory));}finally{rmSync(directory,{recursive:true,force:true});}};
const put=(file:string,text:string)=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
const tree=(directory:string)=>{
 const root=join(directory,"live"),live=()=>Object.fromEntries((Object.keys(FILES) as Name[]).map(name=>[name,readFileSync(join(root,name),"utf8")])) as Record<Name,string>;
 mkdirSync(join(root,"locks"),{recursive:true});put(join(directory,"landings.md"),"");put(join(root,"landings.md"),"# landings\n");
 put(join(root,"tsconfig.json"),JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));put(join(root,"package.json"),"{}");
 symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
 for(const [name,text] of Object.entries(FILES))put(join(root,name),text);
 const stage=(id:string,names:readonly Name[])=>{const at=join(directory,id);landCheckoutV1(root,at,[...names],{lane:"T1",title:id},root,limits);for(const name of names)put(join(at,"tree",name),mine(name));return at;};
 const start=(words:readonly string[],hang="")=>{
  const child=spawn(process.execPath,[join(import.meta.dir,"👶️land.ts"),directory,...words],{env:{...process.env,SEMIO_LAND_E2E_HANG:hang},stdio:["ignore","pipe","pipe"]});let out="",error="";
  child.stdout.on("data",chunk=>{out+=chunk;});child.stderr.on("data",chunk=>{error+=chunk;});
  return {child,ended:new Promise<Readonly<{code:number|null;out:string;error:string}>>(done=>child.on("close",code=>done({code,out,error})))};
 };
 const locks=()=>readdirSync(join(root,"locks")).filter(name=>name.startsWith(policy.locks.directoryPrefix)),leftovers=()=>readdirSync(join(root,"lib")).filter(name=>name.startsWith(".land-"));
 const reached=async()=>{const deadline=Date.now()+60000;while(!existsSync(join(directory,"reached"))){if(Date.now()>deadline)throw Error("the landing did not come this far");await new Promise(done=>setTimeout(done,20));}};
 return {directory,root,live,stage,start,locks,leftovers,reached,record:()=>readFileSync(join(root,"landings.md"),"utf8"),write:(name:Name,text:string)=>writeFileSync(join(root,name),text),land:async<Value=LandResultV1>(...words:string[])=>{const {code,out,error}=await start([...words,"--outage","--json"]).ended;return {code,error,result:JSON.parse(out||"null") as Value};}};
};

test("a, e: a moved file is merged and landed, says what judged it, and a rollback brings back exactly the text of before, with the other side's change",scratch(async env=>{
 const stage=env.stage("mine",["lib/a.ts"]);env.write("lib/a.ts",peer("lib/a.ts"));const before=env.live();
 const {code,error,result}=await env.land(stage);
 expect([code,result.status],error).toEqual([0,"landed"]);
 expect(env.live()).toEqual({...before,"lib/a.ts":both("lib/a.ts")});
 expect(oracle(env.directory,"lib/a.ts")).toBe(both("lib/a.ts"));
 expect(result.merged!.map(row=>[row.path,row.judged])).toEqual([["lib/a.ts",{types:true,rust:false,tests:[]}]]);
 expect(validateLandDocumentV1("Result",result)).toEqual([]);
 expect(env.record()).toContain("Merged: lib/a.ts");expect(env.record()).toContain("the type check");
 const back=await env.land("rollback",result.rollback);
 expect([back.code,back.result.status],back.error).toEqual([0,"rolled-back"]);
 expect([env.live(),env.locks(),env.leftovers()]).toEqual([before,[],[]]);
}),120_000);

test("b: a conflict is refused, nothing is written, and the three texts are named and there",scratch(async env=>{
 const stage=env.stage("mine",["lib/a.ts","lib/c.ts"]);env.write("lib/c.ts",peer("lib/c.ts"));const before=env.live(),record=env.record();
 const {code,result}=await env.land(stage);
 expect([code,result.status,result.conflicts!.map(row=>row.path)]).toEqual([2,"refused",["lib/c.ts"]]);
 expect([result.conflicts![0]!.stage,result.conflicts![0]!.live,result.conflicts![0]!.base].map(file=>readFileSync(file,"utf8"))).toEqual([mine("lib/c.ts"),peer("lib/c.ts"),FILES["lib/c.ts"]]);
 expect([env.live(),env.record(),env.locks(),env.leftovers()]).toEqual([before,record,[],[]]);
}),120_000);

test("c: a batch of two lands together, one of them merged",scratch(async env=>{
 const stages=[env.stage("one",["lib/a.ts"]),env.stage("two",["lib/b.ts"])];env.write("lib/b.ts",peer("lib/b.ts"));const before=env.live();
 const {code,error,result}=await env.land<LandBatchResultV1>("batch",...stages);
 expect([code,result.status],error).toEqual([0,"landed"]);
 expect(env.live()).toEqual({...before,"lib/a.ts":mine("lib/a.ts"),"lib/b.ts":both("lib/b.ts")});
 expect(result.results.map(row=>(row.merged??[]).map(file=>[file.path,file.judged.types]))).toEqual([[],[["lib/b.ts",true]]]);
 expect(validateLandDocumentV1("BatchResult",result)).toEqual([]);
 expect([env.locks(),env.leftovers()]).toEqual([[],[]]);
}),120_000);

test.if(process.platform!=="win32")("d: Ctrl-C in the checks writes nothing and leaves no lock",scratch(async env=>{
 const stage=env.stage("mine",["lib/a.ts","lib/b.ts"]);env.write("lib/b.ts",peer("lib/b.ts"));const before=env.live(),record=env.record(),run=env.start([stage,"--outage"],"gate");
 await env.reached();run.child.kill("SIGINT");
 const {code}=await run.ended;
 expect(code).not.toBe(0);
 expect([env.live(),env.record(),env.locks(),env.leftovers()]).toEqual([before,record,[],[]]);
}),120_000);

test.if(process.platform!=="win32")("d: Ctrl-C while the files are written ends with the whole landing, recorded and told as landed",scratch(async env=>{
 const stage=env.stage("mine",["lib/a.ts","lib/b.ts"]);env.write("lib/b.ts",peer("lib/b.ts"));const before=env.live(),run=env.start([stage,"--outage","--json"],"apply");
 await env.reached();run.child.kill("SIGINT");writeFileSync(join(env.directory,"go"),"");
 const {code,out,error}=await run.ended;
 expect([env.live(),env.locks(),env.leftovers()],error).toEqual([{...before,"lib/a.ts":mine("lib/a.ts"),"lib/b.ts":both("lib/b.ts")},[],[]]);
 expect([code,(JSON.parse(out) as LandResultV1).status],error).toEqual([0,"landed"]);
 expect(env.record()).toContain("mine");
}),120_000);

test("f: a merged file nothing judged is named first, in the last lines, in the result and in the record",scratch(async env=>{
 const stage=env.stage("mine",["lib/a.ts","lib/data.json"]);for(const name of ["lib/a.ts","lib/data.json"] as const)env.write(name,peer(name));
 const {code,out,error}=await env.start([stage,"--outage"]).ended,lines=out.trimEnd().split("\n").filter(line=>/lib\/(?:a\.ts|data\.json) \(/u.test(line));
 expect(code,error).toBe(0);
 expect(lines).toHaveLength(2);
 expect(lines[0]).toContain("lib/data.json");expect(lines[0]).toContain("--hold");
 expect(lines[1]).toContain("the type check");
 const record=env.record();
 expect(record.indexOf("NOTHING JUDGED")).toBeGreaterThan(-1);expect(record.indexOf("NOTHING JUDGED")).toBeLessThan(record.indexOf("Merged: lib/a.ts"));
}),120_000);
