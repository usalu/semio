import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {closeSync,mkdirSync,mkdtempSync,openSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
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


test("Cargo configuration parent links are refused rather than followed",()=>{
 const parent=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"held-cargo-link-")),root=join(parent,"root"),target=join(parent,"outside"),lane=join(parent,"lane");
 try{mkdirSync(root);mkdirSync(target);mkdirSync(lane);writeFileSync(join(target,"config.toml"),"outside");try{symlinkSync(target,join(root,".cargo"),"dir");symlinkSync(target,join(lane,".cargo"),"dir");}catch(error){if(process.platform==="win32"&&["EPERM","EACCES"].includes((error as NodeJS.ErrnoException).code??""))return;throw error;}expect(()=>snapshotEnumerateV1(root,[])).toThrow();expect(()=>snapshotThawLinksV1(lane,[])).toThrow();expect(readFileSync(join(target,"config.toml"),"utf8")).toBe("outside");}finally{rmSync(parent,{recursive:true,force:true});}
});


test("unsupported inventory protocols fall back without accepting stale helper output",async()=>{
 const protocol=inventory.definitions.Protocol.const;expect(protocol.argument).toBe("--inventory-source-snapshot-v2");expect(protocol.ready).toBe("source-snapshot-inventory-v2");expect(protocol.deltaArgument).toBe("--inventory-source-delta-v2");expect(protocol.deltaReady).toBe("source-snapshot-delta-v2");
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"inventory-v2-"));
 try{mkdirSync(join(root,".cargo"));writeFileSync(join(root,".cargo","config.toml"),"config");writeFileSync(join(root,".cargo","credentials.toml"),"secret");const request={root,roots:[],rustRoots:[],rootInputs:fixture.rootInputs,excludedSegments:[],heavyMembers:[]};const unsupported=Bun.which("python3")??Bun.which("python");expect(unsupported).not.toBeNull();expect(await snapshotNativeFingerprintsV1(request,undefined,undefined,unsupported!)).toBeUndefined();expect(await snapshotNativeDeltaV1(request,join(root,"absent"),undefined,undefined,unsupported!)).toBeUndefined();
  const old=Bun.which("repo");if(old){const result=Bun.spawnSync([old,protocol.argument],{stdin:Buffer.from(JSON.stringify({version:1,...request}))});if(!result.stdout.toString().startsWith(protocol.ready+"\n"))expect(await snapshotNativeFingerprintsV1(request,undefined,undefined,old)).toBeUndefined();else{const rows=await snapshotNativeFingerprintsV1(request,undefined,undefined,old);expect(rows?.has(".cargo/config.toml")).toBe(true);expect(rows?.has(".cargo/credentials.toml")).toBe(false);}const delta=Bun.spawnSync([old,protocol.deltaArgument],{stdin:Buffer.from(JSON.stringify({version:1,...request,cut:join(root,"absent")}))});if(!delta.stdout.toString().startsWith(protocol.deltaReady+"\n"))expect(await snapshotNativeDeltaV1(request,join(root,"absent"),undefined,undefined,old)).toBeUndefined();}
 }finally{rmSync(root,{recursive:true,force:true});}
});
