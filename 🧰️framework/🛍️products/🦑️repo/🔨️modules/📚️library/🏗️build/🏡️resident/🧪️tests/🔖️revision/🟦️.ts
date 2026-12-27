/** 🔖️ Contract: the identity of a live host service carries the digest of the code it runs on, so a service that has run since the night on older code is another implementation than a client on the current code and retires; the sealed door digest still wins, the same root and code always give the same identity, and the digest equals an independent Python computation over the files the policy names.
 * @see ../../../🧭️invocation/🛰️plan/🟦️.ts */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {existsSync,statSync} from "node:fs";
import {join} from "node:path";
import {hostImplementationV1,hostServiceRevisionPathsV1,hostServiceRevisionV1} from "../../../🧭️invocation/🛰️plan/🟦️.ts";
import {HOST_POLICY_V1} from "../../📨️protocol/🎚️policy/🟨️.mjs";

const library=fileURLToPath(new URL("../../../",import.meta.url));
test("the host policy identifies its slice pool and snapshot reader under unique keys",()=>{
 const policy=join(library,"🏡️resident/🧬️schema/🔣️.json");
 const fixture=fileURLToPath(new URL("./host-components.json",import.meta.url));
 const script=`import json,sys
def unique(pairs):
    result = dict(pairs)
    assert len(result) == len(pairs), "duplicate host policy key"
    return result
with open(sys.argv[1], encoding="utf-8") as policy:
    files = json.load(policy, object_pairs_hook=unique)["definitions"]["HostPolicy"]["const"]["serviceRevisionFiles"]
with open(sys.argv[2], encoding="utf-8") as fixture:
    assert all(files.count(name) == 1 for name in json.load(fixture))`;
 const checked=spawnSync(Bun.which("python3")??"python3",["-I","-c",script,policy,fixture],{encoding:"utf8"});
 expect(checked.status,checked.stderr).toBe(0);
});

test("the captured worker retirement implementation and policy move the resident revision",()=>{
 const {mkdtempSync,mkdirSync,writeFileSync,rmSync,readFileSync}=require("node:fs") as typeof import("node:fs"),{tmpdir}=require("node:os") as typeof import("node:os");
 const base=mkdtempSync(join(tmpdir(),"rev-")),deep=join(base,"a","b","c","d","e","lib");
 try{
  const write=(path:string,text:string)=>{const full=join(deep,path);mkdirSync(join(full,".."),{recursive:true});writeFileSync(full,text);};
  for(const path of HOST_POLICY_V1.serviceRevisionFiles as string[])if(!path.endsWith("/"))write(path,"initial "+path);
  const fixture=JSON.parse(readFileSync(fileURLToPath(new URL("./host-components.json",import.meta.url)),"utf8")) as string[];
  for(const path of fixture.filter(path=>path.includes("📏️headroom/"))){const before=hostServiceRevisionV1(deep);write(path,"changed "+path);expect(hostServiceRevisionV1(deep),path).not.toBe(before);}
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("the revision equals an independent Python digest of the named files and the modules of the named folders that they import and every named file and folder exists",()=>{
 const files=HOST_POLICY_V1.serviceRevisionFiles as string[];expect(files.length).toBeGreaterThan(5);
 for(const path of files){const full=join(library,path);expect(existsSync(full),path).toBe(true);expect(statSync(full).isDirectory(),path).toBe(path.endsWith("/"));}
 const script="import sys,json,hashlib,os,re\nbase,names=sys.argv[1],json.loads(sys.argv[2])\nskip=('\\U0001F9EA\\ufe0ftests','\\U0001F4D6\\ufe0ftexts')\nfiles=[n for n in names if not n.endswith('/')]\nbounds=[os.path.normpath(os.path.join(base,n))+os.sep for n in names if n.endswith('/')]\npat=re.compile(r\"\"\"(?:\\bfrom\\s*|\\bimport\\s*\\(\\s*|\\bimport\\s+)([\"'])(\\.{1,2}/[^\"'\\n]+)\\1\"\"\")\ndef imports(path):\n    if not path.endswith(('.ts','.mjs')): return []\n    try: text=open(path,encoding='utf8').read()\n    except OSError: return []\n    return [os.path.normpath(os.path.join(os.path.dirname(path),m.group(2))) for m in pat.finditer(text)]\ndef inside(path):\n    return any(path.startswith(b) for b in bounds) and not any(part in skip for part in path.split(os.sep)) and path.endswith(('.ts','.mjs','.json'))\nstack=[q for f in files for q in imports(os.path.normpath(os.path.join(base,f)))]\nfound=set()\nwhile stack:\n    q=stack.pop()\n    if q in found or not inside(q) or not os.path.isfile(q): continue\n    found.add(q); stack.extend(imports(q))\nrel=sorted({os.path.relpath(q,os.path.normpath(base)).replace(os.sep,'/') for q in found}-set(files),key=lambda x:x.encode())\nh=hashlib.sha256()\nfor p in files+rel:\n    h.update((p+'\\0').encode())\n    try: h.update(open(os.path.normpath(os.path.join(base,p)),'rb').read())\n    except OSError: h.update(b'absent')\nprint(h.hexdigest())";
 const run=spawnSync(Bun.which("python3")??"python3",["-I","-c",script,library,JSON.stringify(files)],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 expect(hostServiceRevisionV1()).toBe(run.stdout.trim());
});

test("a live identity is stable, differs by root and seal, includes the code revision and yields to the sealed digest",()=>{
 const live=hostImplementationV1("/r",{});
 expect(hostImplementationV1("/r",{})).toBe(live);expect(hostImplementationV1("/s",{})).not.toBe(live);expect(hostImplementationV1("/r",{SEMIO_REPO_SEAL:"x"})).not.toBe(live);
 expect(live).not.toBe(createHash("sha256").update("live\0/r\0").digest("hex"));
 expect(live).toBe(createHash("sha256").update("live\0/r\0\0"+hostServiceRevisionV1()).digest("hex"));
 const sealed="a".repeat(64);expect(hostImplementationV1("/r",{SEMIO_SEALED_DOOR_DIGEST:sealed})).toBe(sealed);
});

test("the worker entry itself is excluded from the service identity while explicitly named captured dependencies are included",()=>{
 const files=hostServiceRevisionPathsV1();
 expect(files.filter(path=>path.endsWith("slice-pool/\u{1F477}\uFE0Fworker.ts"))).toEqual([]);
 for(const path of files)expect(path.endsWith(".ts")||path.endsWith(".mjs")||path.endsWith(".json")).toBe(true);
});

test("the capacity rules a waiting service decides with are part of its identity: the decision and the gate of the process host capacity folder, without tests or texts",()=>{
 const files=hostServiceRevisionPathsV1(),capacity="../../../../../\u{1F528}\uFE0Fmodules/\u{1F3C3}\uFE0Fprocess/\u{1F3D7}\uFE0Fbuild/\u{1F321}\uFE0Fhost-capacity/";
 for(const member of ["\u{1F4CF}\uFE0Fdecision/\u{1F7E6}\uFE0F.ts","\u{1F3AB}\uFE0Fgate/\u{1F7E6}\uFE0F.ts","\u{1F4E1}\uFE0Fsampling/\u{1F7E6}\uFE0F.ts"])expect(files).toContain(capacity+member);
 expect(files.filter(path=>path.includes("/\u{1F9EA}\uFE0Ftests/")||path.includes("/\u{1F4D6}\uFE0Ftexts/"))).toEqual([]);
 expect(new Set(files).size).toBe(files.length);
});

test("only plan-semantics inputs move the identity: an edit of a test, a text, a doc, an unrelated module or the client-side launchd start path keeps it, an edit of the plan code or of the schema moves it",()=>{
 const {mkdtempSync,mkdirSync,writeFileSync,rmSync}=require("node:fs") as typeof import("node:fs"),{tmpdir}=require("node:os") as typeof import("node:os");
 const base=mkdtempSync(join(tmpdir(),"rev-")),deep=join(base,"a","b","c","d","e","lib");
 try{
  const write=(path:string,text:string)=>{const full=join(deep,path);mkdirSync(join(full,".."),{recursive:true});writeFileSync(full,text);};
  for(const path of HOST_POLICY_V1.serviceRevisionFiles as string[]){if(path.endsWith("/")){write(path+"\u{1F4CF}️decision/\u{1F7E6}️.ts","rule");}else write(path,"code of "+path);}
  const before=hostServiceRevisionV1(deep);
  write("\u{1F3E1}️resident/\u{1F9EA}️tests/x/\u{1F7E6}️.ts","a test");write("\u{1F3E1}️resident/README.md","a doc");write("\u{1F578}️graph/unrelated/\u{1F7E8}️.mjs","an unrelated module");
  write("\u{1F3E1}️resident/\u{1F3D7}️composition/\u{1F310}️host/\u{1F34E}️launchd/\u{1F7E8}️.mjs","the client-side start path, edited");
  write("\u{1F3E1}️resident/\u{1F9EA}️tests/\u{1F9EC}️generation-cap/\u{1F7E6}️.ts","another test");
  expect(hostServiceRevisionV1(deep)).toBe(before);
  expect(HOST_POLICY_V1.serviceRevisionFiles.some((path:string)=>path.includes("launchd"))).toBe(false);
  for(const path of ["🕸️graph/📥️inference/🔎️owner-discovery/🕸️wasm-outputs/🟦️.ts","🕸️graph/📥️inference/🔎️owner-discovery/🕸️wasm-outputs/🧬️schema/🔣️.json","../../../../../🔨️modules/🧬️schema/✅️validator/🟦️.ts"]){const previous=hostServiceRevisionV1(deep);write(path,"changed "+path);expect(hostServiceRevisionV1(deep),path).not.toBe(previous);}
  write("\u{1F3E1}️resident/\u{1F50C}️ports/\u{1F9ED}️plan/\u{1F7E8}️.mjs","plan code, edited");
  const planEdited=hostServiceRevisionV1(deep);expect(planEdited).not.toBe(before);
  write("\u{1F3E1}️resident/\u{1F9EC}️schema/\u{1F523}️.json","{\"schema\":2}");
  expect(hostServiceRevisionV1(deep)).not.toBe(planEdited);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("only the capacity modules the service files import (directly or through each other) are service code: an edit of an unimported capacity module never moves the identity, a module a service file starts to import does",()=>{
 const {mkdtempSync,mkdirSync,writeFileSync,rmSync}=require("node:fs") as typeof import("node:fs"),{tmpdir}=require("node:os") as typeof import("node:os");
 const base=mkdtempSync(join(tmpdir(),"rev-")),deep=join(base,"a","b","c","d","e","lib");
 try{
  const write=(path:string,text:string)=>{const full=join(deep,path);mkdirSync(join(full,".."),{recursive:true});writeFileSync(full,text);};
  const capacity=(HOST_POLICY_V1.serviceRevisionFiles as string[]).find(path=>path.includes("process/🏗️build/🌡️host-capacity/")&&path.endsWith("/"))!;
  for(const path of HOST_POLICY_V1.serviceRevisionFiles as string[])if(!path.endsWith("/"))write(path,"code of "+path);
  write(capacity+"a/\u{1F7E6}\uFE0F.ts","export const a=1;");write(capacity+"b/\u{1F7E6}\uFE0F.ts","export const b=1;");write(capacity+"c/\u{1F7E6}\uFE0F.ts","export const c=1;");
  const entry=(HOST_POLICY_V1.serviceRevisionFiles as string[]).find(path=>!path.endsWith("/")&&path.endsWith(".mjs"))!,depth=entry.split("/").length-1;
  const toCapacity=(name:string)=>"../".repeat(depth)+capacity+name+"/\u{1F7E6}\uFE0F.ts";
  const none=hostServiceRevisionPathsV1(deep);expect(none.some(path=>path.startsWith(capacity))).toBe(false);
  const before=hostServiceRevisionV1(deep);
  write(capacity+"c/\u{1F7E6}\uFE0F.ts","export const c=2;");expect(hostServiceRevisionV1(deep)).toBe(before);
  write(entry,"import {a} from \""+toCapacity("a")+"\";");
  const chained=hostServiceRevisionPathsV1(deep);expect(chained.filter(path=>path.startsWith(capacity))).toEqual([capacity+"a/\u{1F7E6}\uFE0F.ts"]);
  const withA=hostServiceRevisionV1(deep);expect(withA).not.toBe(before);
  write(capacity+"a/\u{1F7E6}\uFE0F.ts","import {b} from \""+"../b/\u{1F7E6}\uFE0F.ts"+"\";export const a=1;");
  expect(hostServiceRevisionPathsV1(deep).filter(path=>path.startsWith(capacity))).toEqual([capacity+"a/\u{1F7E6}\uFE0F.ts",capacity+"b/\u{1F7E6}\uFE0F.ts"]);
  const chain=hostServiceRevisionV1(deep);write(capacity+"b/\u{1F7E6}\uFE0F.ts","export const b=2;");expect(hostServiceRevisionV1(deep)).not.toBe(chain);
  write(capacity+"c/\u{1F7E6}\uFE0F.ts","export const c=3;");const settled=hostServiceRevisionV1(deep);write(capacity+"c/\u{1F7E6}\uFE0F.ts","export const c=4;");expect(hostServiceRevisionV1(deep)).toBe(settled);
 }finally{rmSync(base,{recursive:true,force:true});}
});


test("the resident root capacity implementation changes service identity",()=>{
 const {mkdtempSync,mkdirSync,writeFileSync,rmSync}=require("node:fs") as typeof import("node:fs"), {tmpdir}=require("node:os") as typeof import("node:os");
 const root=mkdtempSync(join(tmpdir(),"host-capacity-revision-")), path="🌡️host-capacity/🟦️.ts";
 try {
  expect(hostServiceRevisionPathsV1()).toContain(path);
  mkdirSync(join(root,"🌡️host-capacity"),{recursive:true});
  writeFileSync(join(root,path),"old requester");
  const before=hostServiceRevisionV1(root);
  writeFileSync(join(root,path),"owned requester");
  expect(hostServiceRevisionV1(root)).not.toBe(before);
 } finally { rmSync(root,{recursive:true,force:true}); }
});
