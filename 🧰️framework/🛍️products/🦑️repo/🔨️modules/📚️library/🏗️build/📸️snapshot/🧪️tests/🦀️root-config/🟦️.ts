import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,closeSync,mkdirSync,mkdtempSync,openSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import Ajv from "ajv";
import policy from "../../🔣️.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {snapshotCaptureV1,snapshotEnumerateV1,snapshotThawLinksV1} from "../../🟦️.ts";
import {snapshotNativeFingerprintsV1,snapshotNativeDeltaV1} from "../../📋️inventory/🟦️.ts";
import inventory from "../../📋️inventory/🔣️.json" with {type:"json"};
import {snapshotInClosureV1} from "../../⏩️advance/🟦️.ts";
import {cargoSourceIdentityV1} from "../../../🧭️invocation/🗓️schedule/🦀️source/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const graph={directories:new Map([["a","crates/a"]]),byDirectory:new Map([["crates/a","a"]]),dependencies:new Map([["a",[]]]),reverse:new Map(),workspaces:new Map([["a","Cargo.toml"]]),owners:new Map([["crates/a","a"]])};
test("root Cargo configuration is in the held manifest and changes the portable source identity",async()=>{
 const parent=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"held-cargo-config-")),root=join(parent,"root"),base=join(parent,"snapshot");
 try{
  for(const [name,value] of Object.entries(fixture.files)){mkdirSync(dirname(join(root,name)),{recursive:true});writeFileSync(join(root,name),value);}
  expect(new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Policy"})(policy)).toBe(true);
  const oracle=spawnSync("python3",["-I","-c",`import json,sys
v=json.load(sys.stdin)
print(json.dumps(sorted(x for x in v["files"] if x in v["rootInputs"])))`],{input:JSON.stringify(fixture),encoding:"utf8"});expect(oracle.status).toBe(0);
  const listed=snapshotEnumerateV1(root,[]),selected=[...listed.keys()].filter(name=>name.startsWith(".cargo/")).sort();expect(selected).toEqual(JSON.parse(oracle.stdout));for(const name of fixture.rootInputs)expect(snapshotInClosureV1(name,[])).toBe(true);for(const name of fixture.excluded)expect(snapshotInClosureV1(name,[])).toBe(false);
  const capture=()=>snapshotCaptureV1({root,lane:"fixture"},{base,heavyMembers:[],link:async()=>{},sleep:async()=>{}}),identify=(receipt:Awaited<ReturnType<typeof capture>>)=>{const fd=openSync(join(base,"fixture.manifest.json"),"r");try{return cargoSourceIdentityV1({root:receipt.snapshotRoot,cwd:receipt.snapshotRoot,args:["cargo","--","test","-p","a"],receipt,manifest:fd,graph});}finally{closeSync(fd);}};
  const first=await capture(),identity=identify(first),manifest=JSON.parse(readFileSync(join(base,"fixture.manifest.json"),"utf8"));for(const name of fixture.rootInputs)expect(manifest.entries[name]).toBeDefined();for(const name of fixture.excluded)expect(manifest.entries[name]).toBeUndefined();
  writeFileSync(join(root,".cargo/config.toml"),"[build]\njobs=3\n");const next=await capture();expect(next.digest).not.toBe(first.digest);expect(identify(next).digest).not.toBe(identity.digest);
 }finally{rmSync(parent,{recursive:true,force:true});}
});


test("an executable Cargo input accepts the canonical held receipt and refuses mode drift",async()=>{
 const parent=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"held-cargo-mode-")),root=join(parent,"root"),base=join(parent,"snapshot");
 try{
  const files={...fixture.files,[fixture.executableInput]:"#!/bin/sh\nexit 0\n"};
  for(const [name,value] of Object.entries(files)){mkdirSync(dirname(join(root,name)),{recursive:true});writeFileSync(join(root,name),value);}
  if(process.platform!=="win32")chmodSync(join(root,fixture.executableInput),0o755);
  const receipt=await snapshotCaptureV1({root,lane:"fixture"},{base,heavyMembers:[],link:async()=>{},sleep:async()=>{}});
  const manifestPath=join(base,"fixture.manifest.json"),manifest=JSON.parse(readFileSync(manifestPath,"utf8"));
  const oracle=spawnSync("python3",["-I","-c",`import hashlib,json,os,sys
from pathlib import Path
v=json.load(sys.stdin)
root=Path(v["root"])
paths=sorted(v["paths"],key=str.encode)
rows={path:(hashlib.sha256((root/path).read_bytes()).hexdigest(),os.name!="nt" and bool((root/path).stat().st_mode&0o111)) for path in paths}
receipt=hashlib.sha256(b"".join(path.encode()+b"\\0"+rows[path][0].encode()+(b"\\0x" if rows[path][1] else b"")+b"\\n" for path in paths)).hexdigest()
portable=hashlib.sha256(json.dumps([[path,rows[path][0]] for path in paths],ensure_ascii=False,separators=(",",":")).encode()).hexdigest()
print(json.dumps({"receipt":"sha256:"+receipt,"portable":portable,"paths":paths}))`],{input:JSON.stringify({root,paths:Object.keys(files).filter(name=>!fixture.excluded.includes(name))}),encoding:"utf8"});
  expect(oracle.status,oracle.stderr).toBe(0);
  const expected=JSON.parse(oracle.stdout);
  expect(Object.keys(manifest.entries).sort()).toEqual(expected.paths);
  expect(receipt.digest).toBe(expected.receipt);
  const fd=openSync(manifestPath,"r");
  try{
   const identify=()=>cargoSourceIdentityV1({root:receipt.snapshotRoot,cwd:receipt.snapshotRoot,args:["cargo","--","test","-p","a"],receipt,manifest:fd,graph});
   expect(identify().digest).toBe(expected.portable);
   if(process.platform!=="win32"){
    chmodSync(join(receipt.snapshotRoot,fixture.executableInput),0o644);
    expect(identify).toThrow("cargo-source-mode-differs-from-held-cut");
   }
  }finally{closeSync(fd);}
 }finally{rmSync(parent,{recursive:true,force:true});}
});


test("Cargo configuration parent links are refused rather than followed",()=>{
 const parent=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"held-cargo-link-")),root=join(parent,"root"),target=join(parent,"outside"),lane=join(parent,"lane");
 try{mkdirSync(root);mkdirSync(target);mkdirSync(lane);writeFileSync(join(target,"config.toml"),"outside");try{symlinkSync(target,join(root,".cargo"),"dir");symlinkSync(target,join(lane,".cargo"),"dir");}catch(error){if(process.platform==="win32"&&["EPERM","EACCES"].includes((error as NodeJS.ErrnoException).code??""))return;throw error;}expect(()=>snapshotEnumerateV1(root,[])).toThrow();expect(()=>snapshotThawLinksV1(lane,[])).toThrow();expect(readFileSync(join(target,"config.toml"),"utf8")).toBe("outside");}finally{rmSync(parent,{recursive:true,force:true});}
});


test("unsupported inventory protocols fall back without accepting stale helper output",async()=>{
 const protocol=inventory.definitions.Protocol.const;
 expect(protocol.argument).toBe("--inventory-source-snapshot-v2");
 expect(protocol.ready).toBe("source-snapshot-inventory-v3");
 expect(protocol.deltaArgument).toBe("--inventory-source-delta-v2");
 expect(protocol.deltaReady).toBe("source-snapshot-delta-v3");
 const parent=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"inventory-wire-")),root=join(parent,"root"),base=join(parent,"snapshot");
 try{
  mkdirSync(join(root,".cargo"),{recursive:true});
  const config=join(root,".cargo","config.toml"),cut=join(base,"fixture.manifest.json");
  mkdirSync(join(root,"crates","a"),{recursive:true});
  writeFileSync(join(root,"Cargo.toml"),fixture.files["Cargo.toml"]);
  writeFileSync(join(root,"crates/a/Cargo.toml"),fixture.files["crates/a/Cargo.toml"]);
  writeFileSync(join(root,fixture.inventoryRequests.staging),"replica intermediate");
  writeFileSync(join(root,fixture.inventoryRequests.authored),"authored input");
  writeFileSync(config,"config");writeFileSync(join(root,".cargo","credentials.toml"),"secret");
  await snapshotCaptureV1({root,lane:"fixture"},{base,heavyMembers:[],link:async()=>{},sleep:async()=>{}});
  const manifest=JSON.parse(readFileSync(cut,"utf8"));
  expect(Object.hasOwn(manifest.entries,fixture.inventoryRequests.staging)).toBe(false);
  expect(Object.hasOwn(manifest.entries,fixture.inventoryRequests.authored)).toBe(true);
  const request={root,roots:["crates"],rustRoots:[],rootInputs:fixture.rootInputs,excludedSegments:[],heavyMembers:[]};
  const wire={version:inventory.definitions.Request.properties.version.const,...request};
  const requestSchema=new Ajv({strict:false}).compile({...inventory,$ref:"#/definitions/Request"});
  const deltaSchema=new Ajv({strict:false}).compile({...inventory,$ref:"#/definitions/DeltaRequest"});
  expect(wire.version).toBe(fixture.inventoryRequests.current);
  expect(requestSchema(wire)).toBe(true);
  expect(deltaSchema({...wire,cut})).toBe(true);
  const priorWire={...wire,version:fixture.inventoryRequests.prior};
  expect(requestSchema(priorWire)).toBe(false);
  expect(deltaSchema({...priorWire,cut})).toBe(false);
  const unsupported=Bun.which("python3")??Bun.which("python");expect(unsupported).not.toBeNull();
  expect(await snapshotNativeFingerprintsV1(request,undefined,undefined,unsupported!)).toBeUndefined();
  expect(await snapshotNativeDeltaV1(request,cut,undefined,undefined,unsupported!)).toBeUndefined();
  const candidate=process.env.SEMIO_TEST_INVENTORY_REPO??Bun.which("repo");
  if(candidate){
   const result=Bun.spawnSync([candidate,protocol.argument],{stdin:Buffer.from(JSON.stringify(wire))});
   const rows=await snapshotNativeFingerprintsV1(request,undefined,undefined,candidate);
   const prior=Bun.spawnSync([candidate,protocol.argument],{stdin:Buffer.from(JSON.stringify(priorWire))});
   if(prior.stdout.toString().startsWith(protocol.ready+"\n"))expect(rows).toBeUndefined();
   if(!result.stdout.toString().startsWith(protocol.ready+"\n"))expect(rows).toBeUndefined();
   else{
    expect(rows?.has(".cargo/config.toml")).toBe(true);
    expect(rows?.has(".cargo/credentials.toml")).toBe(false);
    expect(rows?.has(fixture.inventoryRequests.staging)).toBe(false);
    expect(rows?.has(fixture.inventoryRequests.authored)).toBe(true);
   }
   writeFileSync(config,"updated configuration");
   const delta=Bun.spawnSync([candidate,protocol.deltaArgument],{stdin:Buffer.from(JSON.stringify({...wire,cut}))});
   const changes=await snapshotNativeDeltaV1(request,cut,undefined,undefined,candidate);
   if(!delta.stdout.toString().startsWith(protocol.deltaReady+"\n"))expect(changes).toBeUndefined();
   else expect(changes).toEqual({todo:[".cargo/config.toml"],gone:[]});
  }
 }finally{rmSync(parent,{recursive:true,force:true});}
});
