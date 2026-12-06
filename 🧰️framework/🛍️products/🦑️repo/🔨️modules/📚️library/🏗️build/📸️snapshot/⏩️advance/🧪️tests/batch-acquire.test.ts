import {expect,test} from "bun:test";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readlinkSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import wire from "../../🪟️copy/🧬️schema/batch-files.json" with {type:"json"};
import {snapshotAcquireV1} from "../🟦️.ts";
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import fixture from "./batch-acquire.json" with {type:"json"};

const executable=process.env.SEMIO_NATIVE_COPY_TEST_REPO;
const shellPath=(value:string)=>"'"+value.replaceAll("'","'\\''")+"'";
test.skipIf(!executable)("normal acquisition invokes native batch and matches retained cold and hot manifests",async()=>{
 const dir=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"ba-")),root=join(dir,"s"),marker=join(dir,"calls"),wrapper=join(dir,"worker");
 const old=process.env.SEMIO_TOOL_SOURCE_SNAPSHOT,recordsCalls=process.platform!=="win32";
 try{
  const leaf=join(root,"🧰️framework/a");mkdirSync(leaf,{recursive:true});
  for(let i=0;i<fixture.regularFiles;i++)writeFileSync(join(leaf,`f${String(i).padStart(2,"0")}.txt`),fixture.contentPrefix+i+"\n");
  let link=false;try{symlinkSync(fixture.linkTarget,join(root,fixture.link));link=true;}catch(error){if(!["EPERM","EACCES","ENOSYS"].includes((error as NodeJS.ErrnoException).code??""))throw error;}
  if(recordsCalls){
   writeFileSync(wrapper,"#!/bin/sh\nif [ \"$1\" = \""+wire.definitions.Protocol.const.argument+"\" ]; then printf x >> "+shellPath(marker)+"; fi\nexec "+shellPath(executable!)+" \"$@\"\n");
   chmodSync(wrapper,0o700);
  }
  async function run(label:string,native:boolean){const store=join(dir,label,"store"),base=join(dir,label,"base");mkdirSync(store,{recursive:true});await storeGateV1.settle(store);if(native)process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=recordsCalls?wrapper:executable!;else delete process.env.SEMIO_TOOL_SOURCE_SNAPSHOT;const options={base,store,heavyMembers:[],link:async()=>{},sleep:async()=>{}};const request={root,lane:"test",mode:"root" as const,base,build:true};const cold=await snapshotAcquireV1(request,options);const hot=await snapshotAcquireV1(request,options);expect(cold?.consistent).toBe(true);expect(hot?.consistent).toBe(true);expect(hot?.copied).toBe(0);expect(hot?.digest).toBe(cold?.digest);for(let i=0;i<fixture.regularFiles;i++)expect(readFileSync(join(cold!.snapshotRoot,"🧰️framework/a",`f${String(i).padStart(2,"0")}.txt`),"utf8")).toBe(fixture.contentPrefix+i+"\n");if(link)expect(readlinkSync(join(cold!.snapshotRoot,fixture.link))).toBe(fixture.linkTarget);return cold!;}
  const retained=await run("retained",false),native=await run("native",true);expect(native.digest).toBe(retained.digest);expect(native.copied).toBe(retained.copied);if(recordsCalls){expect(existsSync(marker)).toBe(true);expect(readFileSync(marker,"utf8").length).toBeGreaterThan(0);}
 }finally{if(old===undefined)delete process.env.SEMIO_TOOL_SOURCE_SNAPSHOT;else process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=old;rmSync(dir,{recursive:true,force:true});}
},30000);
