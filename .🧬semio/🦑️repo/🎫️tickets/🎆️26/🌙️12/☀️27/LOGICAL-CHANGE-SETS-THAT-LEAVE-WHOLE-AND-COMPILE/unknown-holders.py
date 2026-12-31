"""🕵️ Builds unknown-holders-stage: a compiler child is born again only when the common holder census says nobody holds it; an lsof that fails or runs out of time is "unknown" and never "nobody". From g1-m03's text of 21 December, joined by hand; live's better reading of lock owners stays."""
import hashlib,json,os
R="/Users/ueli/Documents/semio/";P="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/";M=os.path.expanduser("~/.local/share/semio/m03-lost-changes/m03/")+P;D=os.path.expanduser("~/.local/share/semio/unknown-holders-stage/");B={};rd=lambda p:open(p,encoding="utf8").read()
def w(p,t):q=D+"tree/"+P+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"w",encoding="utf8").write(t);B[P+p]=hashlib.sha256(open(R+P+p,"rb").read()).hexdigest() if os.path.isfile(R+P+p) else None
def put(p,*pairs):
    t=rd(R+P+p)
    for a,b in pairs:assert t.count(a)==1,(p,t.count(a),a[:90]);t=t.replace(a,b)
    w(p,t)
def cut(t,a,b):i=t.index(a);return t[i:t.index(b,i)]
h=rd(R+P+"🫳️holders.ts");m=rd(M+"🫳️holders.ts");line=lambda t,s:next(x for x in t.split("\n") if s in x)
pre=cut(m,"/** 🗃️ What the holder census is asked","/** 🔌️ The real observations. */");old=cut(h,"/** 🗃️ The `lsof` arguments naming","const commandOfProcessV1=")
port=cut(pre,"/** 🔌️ Where a leftover is observed","/** 🕵️ The processes that really hold");pre=pre.replace(port,'/** 🔌️ Where a leftover is observed to be held: the holders of the asked lease resources (registry, queue ticket or open lease database), the live lane locks below it, the answer of the open-file census, and what a pid runs since when; a pid without a process answer is gone. */\nexport type CompilerHolderPortsV1=Readonly<{leases:(leaseDirectory:string,resources:readonly string[])=>readonly Readonly<{resource:string;pid:number}>[];locks:(directory:string)=>readonly number[];open:(directory:string)=>HolderAnswerV1;process:(pid:number)=>Readonly<{command:string;ageSeconds:number}>|undefined}>;\n\n')
for a,b in(("  if(found.length===HOST_COMMITMENT_HOLDERS_V1.maximumHolders)break;\n",""),(", at most the declared maximum","")):assert pre.count(a)==1,a;pre=pre.replace(a,b)
opened=cut(h," open:directory=>{\n"," process:pid=>{")
put("🫳️holders.ts",(old,pre),('import {spawnSync} from "node:child_process";\n','import {spawnSync} from "node:child_process";\n'+line(m,"import {askHoldersSyncV1")+"\n"),
 ("/** 🔌️ The real observations; every failing probe names nobody. */","/** 🔌️ The real observations. */"),(line(h," leases:(leaseDirectory,directory)=>")," leases:(leaseDirectory,resources)=>resources.flatMap(resource=>{try{const holder=leaseHolderOfV1(leaseDirectory,resource,\"exclusive\");return holder===undefined?[]:[{resource,pid:holder.pid}];}catch{return [];}}),"),(opened,line(m," open:directory=>")+"\n"))
r=rd(R+P+"🔄️rebirth/🟦️.ts");n=rd(M+"🔄️rebirth/🟦️.ts");census=cut(n,"/** 🕵️ Who holds the child","\n\n")+"\n\n";after=n[n.index(census)+len(census):].split("\n")[0]
put("🔄️rebirth/🟦️.ts",(after,census+after),(" holders:()=>readonly CompilerChildHolderV1[];"," holders:()=>CompilerChildCensusV1;"),(line(r,"const named=("),line(n,"const listed=(")+"\n"+line(n,"const named=(")),(line(r,"let lease:Readonly<"),line(n,"let lease:Readonly<")),("if(observed.length===0)break;",'if(observed.kind==="free")break;'),('return {verdict:"busy",waitedMilliseconds:waited,holders:observed};','return {verdict:"busy",waitedMilliseconds:waited,holders:listed(observed)};'))
put("🔄️rebirth/⚙️ports.ts",(line(rd(R+P+"🔄️rebirth/⚙️ports.ts"),"  holders:()=>"),line(rd(M+"🔄️rebirth/⚙️ports.ts"),"  holders:()=>")))
put("💀️birth.ts",(line(rd(R+P+"💀️birth.ts")," holders:(leaseDirectory,directory)=>"),line(rd(M+"💀️birth.ts")," holders:(leaseDirectory,directory)=>")))
T=rd(R+P+"🧪️tests/holders.test.ts");U=rd(M+"🧪️tests/holders.test.ts")
put("🧪️tests/holders.test.ts",(line(T," const port={leases:"),line(U," const port={leases:")),(line(T," const rows=compilerLeftoverHoldersV1("),line(U," const census=compilerLeftoverHoldersV1(")),('test("held refusal includes bounded waits',cut(U,'test("an unknown open-file census is never','test("held refusal includes bounded waits')+'test("held refusal includes bounded waits'))
w("🧪️tests/open-files.json",rd(M+"🧪️tests/open-files.json"));z=rd(M+"🧪️tests/open-files.test.ts");assert z.count(".toEqual(row.question);")==1;w("🧪️tests/open-files.test.ts",z.replace(".toEqual(row.question);",".toEqual(row.question as never);"))
put("🔄️rebirth/🧪️tests/🟦️.test.ts",(line(rd(R+P+"🔄️rebirth/🧪️tests/🟦️.test.ts"),"  holders:()=>{events.push"),line(rd(M+"🔄️rebirth/🧪️tests/🟦️.test.ts"),"  holders:()=>{events.push")))
w("🔄️rebirth/🧪️tests/🕳️unknown-holders/🔣️.json",json.dumps({"cases":[{"name":"an lsof that is killed answers nothing","script":"kill -9 $$","torn":False},{"name":"an lsof that fails with a message it cannot explain","script":"echo 'lsof: no pwd entry, internal error' >&2; exit 1","torn":False},{"name":"an lsof that runs out of time","script":"sleep 3","torn":False},{"name":"an lsof that finds nobody","script":"exit 1","torn":True},{"name":"an lsof that names a holder","script":"printf 'p%s\\ncholder\\nf3\\n' \"$HOLDER\"","torn":False}]},ensure_ascii=False,indent=1)+"\n")
w("🔄️rebirth/🧪️tests/🕳️unknown-holders/🟦️.test.ts",'''import {expect,test} from "bun:test";
import {chmodSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {rebirthCompilerChildV1,type CompilerChildRebirthPortsV1} from "../../🟦️.ts";
import {compilerLeftoverHoldersV1,compilerOpenFileQuestionV1,realHolderPortsV1} from "../../../🫳️holders.ts";
import {askHoldersSyncV1} from "../../../../../../../../../../../../../../🔨️modules/🏃️process/🔎️holder-census/🟦️.ts";
import corpus from "./🔣️.json" with {type:"json"};

const unit=1073741824;

test.skipIf(process.platform==="win32").each(corpus.cases)("the real census decides about the tear-down: $name",async row=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-unknown-holders-"))),child=join(root,"child"),program=join(root,"lsof"),events:string[]=[];
 try{
  mkdirSync(child);writeFileSync(join(child,"unit"),"x");writeFileSync(program,"#!/bin/sh\\nHOLDER="+process.ppid+"\\n"+row.script+"\\n");chmodSync(program,0o755);
  const holders=()=>compilerLeftoverHoldersV1(join(root,"leases"),child,{...realHolderPortsV1,open:directory=>askHoldersSyncV1(compilerOpenFileQuestionV1(directory,false),undefined,{program,args:[],milliseconds:1000,maximumBytes:65536})});
  const ports:CompilerChildRebirthPortsV1={path:child,facts:()=>({committed:true,pinnedFilesystemBytes:4*unit,quotedFilesystemBytes:8*unit}),content:async()=>[],cleanupEmpty:async()=>{},room:()=>({fits:true,floorBytes:0}),holders,gate:async()=>({release:()=>{events.push("release");}}),retire:async()=>{events.push("retire");},birth:async()=>{events.push("birth");},born:()=>true,publish:async()=>{},say:()=>{},pause:async()=>{},now:()=>0};
  const outcome=await rebirthCompilerChildV1(ports,{signal:new AbortController().signal},"opportunistic");
  expect({verdict:outcome.verdict,torn:events.includes("retire")}).toEqual({verdict:row.torn?"reborn":"busy",torn:row.torn});
 }finally{rmSync(root,{recursive:true,force:true});}
},60_000);
''')
json.dump({"version":1,"id":"unknown-holders","lane":"agent","title":"A compiler child is torn down only when the census says nobody holds it, never when lsof gave no answer","after":[],"bases":B,"deletes":[]},open(D+"stage.json","w"),ensure_ascii=False,indent=1);print(len(B),"files")
