/** 🛬️ Contract: a listed member whose manifest is absent leaves the list only when its deletion is known (the newest fleet event of the manifest is a delete; without a replica, git holds it neither in the index nor in HEAD), a machine whose own attestation says more files wait than the declared bound adds, strikes and sorts nothing, and while a member has not arrived the heal stops with our own line and writes nothing. A Python model decides the same cases.
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {renderProgressV1,withProgressSinkV1,type ProgressEventV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🟦️.ts";
import {cargoMembershipFindingsV1,healCargoMembershipV1,prepareCargoWorkspaceInvocation,publishCargoWorkspaceMemberships} from "../../../🟦️.ts";
import fixtures from "./🔣️.json" with {type:"json"};

type Row=(typeof fixtures.cases)[number];
const python=testPythonV1()??"python3",origin="g1-m21",hlc=(at:number):string=>`${fixtures.now+at}-000000-g1-m02`;
const model=`
import json,sys
row=json.load(sys.stdin)
listed,present=row["listed"],row["present"]
def newest(name):
    events=sorted((e for e in row["events"] if e["member"]==name),key=lambda e:e["at"])
    return events[-1]["operation"] if events else None
def awaited(name):
    if row["replica"]=="store": return newest(name)!="delete"
    if row["replica"]=="unreachable": return True
    return row["git"]=="tracked"
absent=[n for n in listed if n not in present]
waiting=[n for n in absent if awaited(n)]
leftover=[n for n in present if n not in listed and newest(n)=="delete"]
record=row["attest"]
behind=record is not None and record["age"]<=600 and record["waiting"]>32
members=listed if behind else sorted([n for n in present if n not in leftover]+waiting)
print(json.dumps({"expected":members,"refused":bool(waiting)}))
`;

const clean=Object.fromEntries(Object.entries(process.env).filter(([name])=>!name.startsWith("GIT_")));
function plant(row:Row):string{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir();mkdirSync(base,{recursive:true});
 const root=mkdtempSync(join(base,"not-arrived-")),write=(file:string,text:string):void=>{mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),text);},manifest=(name:string):string=>`crates/${name}/Cargo.toml`,package_=(name:string):string=>`[package]\nname="${name}"\nversion="0.1.0"\nworkspace="../.."\n`;
 write("Cargo.toml",`[workspace]\nresolver="2"\nmembers=${JSON.stringify(row.listed.map(name=>"crates/"+name))}\n[workspace.metadata.semio.repository]\nschema-version=1\nmember-manifests=["crates/*/Cargo.toml"]\nowner-manifests=[]\nexclude-patterns=[]\n`);
 for(const name of row.present){write(manifest(name),package_(name));utimesSync(join(root,manifest(name)),new Date(fixtures.now),new Date(fixtures.now));}
 if(row.git!==null){
  const git=(...args:string[])=>expect(spawnSync("git",args,{cwd:root,env:clean,encoding:"utf8"}).status,args.join(" ")).toBe(0);
  git("init","-q");
  if(row.git==="tracked"){for(const name of row.listed.filter(name=>!row.present.includes(name)))write(manifest(name),package_(name));git("add","--","crates");for(const name of row.listed.filter(name=>!row.present.includes(name)))rmSync(join(root,"crates",name),{recursive:true});}
 }
 if(row.replica==="none")return root;
 write(".cache/f/machine.json",JSON.stringify({version:1,originId:origin,groupId:"g1",storeRoot:join(root,"store")}));
 if(row.attest!==null)write(`store/v1/origins/${origin}/attest.json`,JSON.stringify({version:1,originId:origin,wallMs:Date.now()-row.attest.age*1000,sync:row.attest.sync,queue:{incoming:row.attest.waiting,checkout:row.attest.waiting}}));
 if(row.replica==="unreachable")return root;
 write("store/v1/origins/g1-m02/segments/000000000000.jsonl",row.events.map(event=>JSON.stringify({version:1,hlc:hlc(event.at),operation:event.operation,path:manifest(event.member),...event.operation==="put"?{sha256:"a".repeat(64),bytes:1,executable:false}:{},base:null})+"\n").join(""));
 return root;
}
const members=(root:string):string[]=>(Bun.TOML.parse(readFileSync(join(root,"Cargo.toml"),"utf8")) as {workspace:{members:string[]}}).workspace.members.map(entry=>entry.slice("crates/".length));
const said=(events:readonly ProgressEventV1[],language:"en"|"de"):string=>events.map(event=>renderProgressV1(event,language)).join("\n");

for(const row of fixtures.cases)test(row.id,async()=>{
 const answer=spawnSync(python,["-I","-c",model],{input:JSON.stringify(row),encoding:"utf8"});
 expect(answer.status,answer.stderr).toBe(0);
 expect(JSON.parse(answer.stdout)).toEqual({expected:row.expected,refused:row.refused});
 const control={signal:new AbortController().signal} as never,build=(root:string):string[]=>["build","--manifest-path",join(root,"Cargo.toml")];
 const heal=(root:string)=>healCargoMembershipV1(root,build(root),root,{},control,{lock:async()=>{},report:()=>{}});
 const events:ProgressEventV1[]=[],published=plant(row),healed=plant(row),before=readFileSync(join(healed,"Cargo.toml"),"utf8");
 let outcome:Promise<unknown>|undefined;
 try{
  withProgressSinkV1(event=>{events.push(event);},()=>{publishCargoWorkspaceMemberships(published,"write");outcome=heal(healed).then(()=>undefined,(error:unknown)=>error);});
  expect(members(published),"a published list").toEqual(row.expected);
  expect(cargoMembershipFindingsV1(published).filter(finding=>finding.kind==="dangling")).toEqual([]);
  const refusal=await outcome;
  if(row.refused){
   expect(String((refusal as Error)?.message)).toMatch(/beta/u);
   expect(readFileSync(join(healed,"Cargo.toml"),"utf8"),"nothing is repaired to get going").toBe(before);
   for(const [language,words] of [["en","has not arrived on this machine"],["de","ist auf diesem Rechner nicht angekommen"],["en","Not yet on this machine (1): crates/beta, listed by Cargo.toml."],["de","Noch nicht auf diesem Rechner (1): crates/beta"]] as const)expect(said(events,language)).toContain(words);
   const storage={version:1 as const,directory:join(healed,"preparation"),leaseDirectory:join(healed,"leases"),program:join(healed,"📜️script.ts")};
   await expect(prepareCargoWorkspaceInvocation(storage,healed,build(healed),healed,{},control),"the preparation ends with our line").rejects.toThrow(/member-not-arrived/u);
  }else{
   expect(refusal).toBeUndefined();
   expect(members(healed),"the healed list").toEqual(row.expected);
  }
  const behind=row.attest!==null&&row.attest.age<=600&&row.attest.waiting>32;
  expect(said(events,"en").includes("files waiting to be applied")).toBe(behind);
  if(behind)expect(readFileSync(join(healed,"Cargo.toml"),"utf8"),"a behind machine writes nothing").toBe(before);
  for(const name of row.present)expect(existsSync(join(published,"crates",name,"Cargo.toml"))).toBe(true);
 }finally{for(const root of[published,healed])rmSync(root,{recursive:true,force:true});}
},60_000);
