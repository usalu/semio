import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import {readRustPolicyV1,rustVerdictV1,validateRustDocumentV1,type RustErrorV1,type RustScopeV1} from "../../🟦️.ts";
import {rustBaselineV1,rustGateV1,type RustFleetOutcomeV1,type RustFleetRequestV1} from "../../🚦️gate/🟦️.ts";

const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{mkdirSync(artifacts,{recursive:true});const directory=mkdtempSync(join(artifacts,"semio-rust-baseline-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
const oracle=JSON.parse(run.stdout) as Record<string,{classes:Record<string,string>;status:string}>;

test("a failure blocks only as a regression: same error on the live baseline is pre-existing unless the stage touches the crate or the directory of the failing file; a changed error counts (Python oracle)",()=>{
 expect(run.status).toBe(0);
 for(const row of fixture.cases){
  const scope:RustScopeV1={touched:row.touched,dependents:row.dependents.filter(crate=>!row.touched.includes(crate)).map(crate=>({crate,depth:1,via:row.touched[0]!})),mode:"callers"},errors=new Map(Object.entries(row.failing) as [string,RustErrorV1][]);
  const verdict=rustVerdictV1({scope,errors,built:new Set(),faults:[],groups:[],known:new Map(Object.entries(row.baseline) as [string,RustErrorV1][]),touchedDirectories:row.touchedDirectories});
  expect([row.id,Object.fromEntries(verdict.failures.map(entry=>[entry.crate,entry.preexisting===true?"preexisting":"regression"]))]).toEqual([row.id,oracle[row.id]!.classes]);
  expect([row.id,verdict.status]).toEqual([row.id,oracle[row.id]!.status]);
  expect(validateRustDocumentV1("Verdict",verdict)).toEqual([]);
 }
 expect(oracle["eighteen-pre-existing-and-one-regression"]!.status).toBe("failed");
});

const small=readRustPolicyV1({...policy,gate:{...policy.gate,maximumCrates:100,groupCrates:5,parallel:1}});
const checkout=(directory:string,name:string,edit:Readonly<Record<string,string>>={}):string=>{
 const root=join(directory,name),members=["base",...Array.from({length:29},(_,at)=>"d"+String(at).padStart(2,"0"))];
 write(root,"✏️s/Cargo.toml",`[workspace]\nmembers=[${members.map(member=>JSON.stringify(member)).join(",")}]\nresolver="2"\n`);
 for(const member of members)write(root,`✏️s/${member}/Cargo.toml`,`[package]\nname="${member}"\nversion="0.1.0"\nedition="2021"\n${member==="base"?"":'[dependencies]\nbase={path="../base"}\n'}`);
 write(root,"✏️s/base/src/lib.rs","pub fn one()->u32{1}\n");
 for(const member of members.slice(1))write(root,`✏️s/${member}/src/lib.rs`,"pub fn f()->u32{base::one()}\n");
 for(const [path,text] of Object.entries(edit))write(root,path,text);
 return root;
};
const rename={"✏️s/base/src/lib.rs":"pub fn uno()->u32{1}\n"};
const changeset=()=>({stage:{version:1 as const,id:"s",lane:"H177",title:"t",bases:{},deletes:[]},entries:Object.keys(rename).map(path=>({path,op:"write" as const,base:null,after:createHash("sha256").update(rename[path as keyof typeof rename]).digest("hex"),area:"other"})),bytes:new Map(Object.entries(rename).map(([path,text])=>[path,new TextEncoder().encode(text)]))});
const failure=(crate:string,message="cannot find function `one` in crate `base`",code="E0425"):RustErrorV1=>({code,message,file:`✏️s/${crate}/src/lib.rs`,line:1});
const fleetFailing=(failing:ReadonlySet<string>)=>async(request:RustFleetRequestV1):Promise<RustFleetOutcomeV1>=>{const errors=Object.fromEntries(request.group.crates.filter(crate=>failing.has(crate)).map(crate=>[crate,failure(crate)] as const));return {kind:"done",worker:"g1-m0"+(request.group.id+1),seconds:1,exitCode:Object.keys(errors).length?101:0,errors,built:request.group.crates.filter(crate=>!(crate in errors)),tail:""};};

test("a landing whose failing crates also fail on the live tree passes; a crate whose error the stage changed or that compiles on the live tree blocks; only the failing crates are checked on the baseline; the report separates both lists in en and de",scratch(async directory=>{
 const live=checkout(directory,"live"),overlay=checkout(directory,"overlay",rename),asked:string[][]=[],notices:string[]=[];
 const baseline=(answer:Record<string,RustErrorV1>)=>async(request:{failures:ReadonlyMap<string,RustErrorV1>})=>{asked.push([...request.failures.keys()].sort());return new Map(Object.entries(answer));};
 const calm=await rustGateV1({root:live,overlay,changeset:changeset(),language:"en"},{fleet:fleetFailing(new Set(["d03","d17"])),baseline:baseline({d03:failure("d03"),d17:failure("d17")}),notice:line=>notices.push(line),known:()=>new Map(),environment:{}},small);
 expect(calm.passed).toBe(true);expect(asked).toEqual([["d03","d17"]]);
 expect(calm.lines.join("\n")).toContain("Pre-existing failures (not attributed to this change): 2");expect(calm.lines.join("\n")).not.toContain("Regressions (blocking)");
 expect(notices.some(line=>line.includes("2 crates fail, checking only them on the live tree"))).toBe(true);expect(notices.some(line=>line.includes("2 of 2 failing crates fail the same way"))).toBe(true);
 asked.length=0;
 const mixed=await rustGateV1({root:live,overlay,changeset:changeset(),language:"en"},{fleet:fleetFailing(new Set(["d03","d17","d28"])),baseline:baseline({d03:failure("d03"),d17:failure("d17","cannot find function `old`")}),known:()=>new Map(),environment:{}},small);
 expect(mixed.passed).toBe(false);expect(mixed.verdict.failures.map(row=>[row.crate,row.preexisting===true])).toEqual([["d03",true],["d17",false],["d28",false]]);
 const text=mixed.lines.join("\n");expect(text).toContain("Regressions (blocking): 2");expect(text).toContain("Pre-existing failures (not attributed to this change): 1");expect(text.indexOf("Regressions")).toBeLessThan(text.indexOf("Pre-existing"));
 const german=await rustGateV1({root:live,overlay,changeset:changeset(),language:"de"},{fleet:fleetFailing(new Set(["d03","d28"])),baseline:baseline({d03:failure("d03")}),known:()=>new Map(),environment:{}},small);
 expect(german.lines.join("\n")).toContain("Regressionen (blockierend): 1");expect(german.lines.join("\n")).toContain("Bereits vorhandene Fehler (dieser Änderung nicht zugeschrieben): 1");
}));

test("the board answers first (no baseline run for what it already knows), a touched crate is never asked, no failure asks nothing, and a baseline that says nothing leaves every failure a regression",scratch(async directory=>{
 const live=checkout(directory,"live"),overlay=checkout(directory,"overlay",rename),asked:string[][]=[];
 const baseline=async(request:{failures:ReadonlyMap<string,RustErrorV1>})=>{asked.push([...request.failures.keys()]);return new Map<string,RustErrorV1>();};
 const known=new Map([["d03",failure("d03")]]);
 const first=await rustGateV1({root:live,overlay,changeset:changeset(),language:"en"},{fleet:fleetFailing(new Set(["d03","d17"])),baseline,known:()=>known,environment:{}},small);
 expect(asked).toEqual([["d17"]]);expect(first.verdict.failures.map(row=>[row.crate,row.preexisting===true])).toEqual([["d03",true],["d17",false]]);
 asked.length=0;
 const none=await rustGateV1({root:live,overlay,changeset:changeset(),language:"en"},{fleet:fleetFailing(new Set()),baseline,known:()=>new Map(),environment:{}},small);
 expect(none.passed).toBe(true);expect(asked).toEqual([]);
 const touched=await rustGateV1({root:live,overlay,changeset:changeset(),language:"en"},{fleet:fleetFailing(new Set(["base"])),baseline,known:()=>new Map(),environment:{}},small);
 expect(touched.passed).toBe(false);expect(asked).toEqual([]);
 const control=new AbortController();
 await expect(rustGateV1({root:live,overlay,changeset:changeset(),language:"en"},{fleet:fleetFailing(new Set(["d03"])),baseline:async()=>{control.abort();throw Object.assign(Error("cancelled"),{code:"cancelled"});},signal:control.signal,known:()=>new Map(),environment:{}},small)).rejects.toThrow("cancelled");
}));

test("the default baseline checks only the failing crates on the live tree, merged per workspace and family into shared native runs, and reads the errors cargo names",async()=>{
 const runs:{overlay:string;root:string;crates:readonly string[];workspace:string;family?:string}[]=[],compile=(crate:string)=>JSON.stringify({reason:"compiler-message",package_id:`path+file:///x/${crate}#0.1.0`,message:{level:"error",message:"unresolved import `fs2`",code:{code:"E0432"},spans:[{file_name:`✏️s/${crate}/src/lib.rs`,line_start:3,is_primary:true}]}})+"\n";
 const port=rustBaselineV1((async(request:{root:string;overlay:string;group:{crates:readonly string[];workspace:string;family?:string}})=>{runs.push({root:request.root,overlay:request.overlay,crates:request.group.crates,workspace:request.group.workspace,...request.group.family===undefined?{}:{family:request.group.family}});return {exitCode:101,output:request.group.crates.includes("lease")?compile("lease"):""};}) as never,{},small);
 const failures=new Map<string,RustErrorV1>([["lease",failure("lease")],["proc",failure("proc")],["wasmy",{...failure("wasmy"),family:"wasm"}],["other",failure("other")]]),workspaces=new Map([["lease","Cargo.toml"],["proc","Cargo.toml"],["wasmy","Cargo.toml"],["other","✏️s/Cargo.toml"]]);
 const found=await port({root:"/live",failures,workspaces});
 expect(runs.map(row=>[row.workspace,row.family??"",row.crates])).toEqual([["Cargo.toml","",["lease","proc"]],["Cargo.toml","wasm",["wasmy"]],["✏️s/Cargo.toml","",["other"]]]);
 expect(runs.every(row=>row.overlay==="/live"&&row.root==="/live")).toBe(true);
 expect([...found.keys()]).toEqual(["lease"]);expect(found.get("lease")).toMatchObject({code:"E0432",message:"unresolved import `fs2`"});
});
