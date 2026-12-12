import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync,linkSync,mkdtempSync,mkdirSync,readFileSync,renameSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createHash} from "node:crypto";
import {applyPatch} from "diff";
import {readPatchStageV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import inputsFixture from "./📌️inputs.json" with {type:"json"};
import {patchCargoArgumentsV1,stageCargoSpawnV1,stageCargoV1} from "../../🦀️cargo/🟦️.ts";
import {STAGE_RUN_PROTOCOL_V1} from "../../🟦️.ts";
import {runStageCliV1} from "../../⌨️command/🟦️.ts";
import {readLandPolicyV1} from "../../../🟦️.ts";

const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
test("patch stage validates exact source and postimages against independent diff",()=>{
 const dir=mkdtempSync(join(tmpdir(),"patch-stage-")),root=join(dir,"root"),stage=join(dir,"stage"),{path,before,after,patch}=fixture;
 try {
  mkdirSync(join(root,"✏️s"),{recursive:true});mkdirSync(stage);writeFileSync(join(root,path),before);writeFileSync(join(stage,"input.patch"),patch);
  const descriptor={version:1,lane:"ifc",patch:"input.patch",patchSha256:hash(patch),files:[{path,pre:hash(before),post:hash(after)}]};
  const write=()=>writeFileSync(join(stage,"patch-stage.json"),JSON.stringify(descriptor));write();
  expect(applyPatch(before,patch)).toBe(after);
  const result=readPatchStageV1(root,stage,readLandPolicyV1());
  expect(Buffer.from(result.changeset.bytes.get(path)!).toString()).toBe(after);expect(readFileSync(join(root,path),"utf8")).toBe(before);
  descriptor.files[0]!.post=hash("wrong");write();expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow();
  descriptor.files[0]!.post=hash(after);descriptor.files[0]!.pre=hash("wrong");write();expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow();
  descriptor.files[0]!.pre=hash(before);descriptor.files[0]!.path="../outside";write();expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow();
  descriptor.files[0]!.path=path;descriptor.files.push({...descriptor.files[0]!});write();expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow();descriptor.files.pop();
  descriptor.patchSha256=hash("wrong");write();expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow();descriptor.patchSha256=hash(patch);
  write();rmSync(join(root,path));symlinkSync(join(dir,"outside"),join(root,path));expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow();
 } finally {rmSync(dir,{recursive:true,force:true});}
});


test("patch cargo uses the owned overlay, refuses drift, and cleans its output",async()=>{
 const dir=mkdtempSync(join(tmpdir(),"patch-cargo-")),root=join(dir,"root"),stage=join(dir,"stage"),{path,before,after,patch}=fixture;
 try {
  mkdirSync(join(root,"✏️s"),{recursive:true});mkdirSync(stage);writeFileSync(join(root,path),before);writeFileSync(join(root,"✏️s/Cargo.toml"),"[workspace]\n");writeFileSync(join(stage,"input.patch"),patch);
  for(const name of [".🧬semio/🦑️repo/⚡️cache/implementation/keep",".🧬semio/🦑️repo/🎫️tickets/keep",".🧬semio/🦑️repo/other/⚡️cache/keep","✏️s/other/⚡️cache/keep"]){mkdirSync(join(root,name,".."),{recursive:true});writeFileSync(join(root,name),"kept");}
  writeFileSync(join(stage,"patch-stage.json"),JSON.stringify({version:1,lane:"ifc",patch:"input.patch",patchSha256:hash(patch),files:[{path,pre:hash(before),post:hash(after)}]}));
  let calls=0;
  const request={root,directory:stage,files:["check","--manifest-path","✏️s/Cargo.toml"],language:"en" as const,environment:{}};
  const ports={rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(dir,"base"),policy:readLandPolicyV1(),build:async(_root:string,overlay:string)=>mkdirSync(overlay,{recursive:true}),cargo:async(run:{overlay:string;environment:NodeJS.ProcessEnv})=>{calls++;const cold=run.environment.SEMIO_LAND_RUST_DOOR==="overlay";expect(readFileSync(join(run.overlay,path),"utf8")).toBe(after);expect(existsSync(join(run.overlay,".🧬semio/🦑️repo/⚡️cache"))).toBe(cold);expect(existsSync(join(run.overlay,".🧬semio/🦑️repo/🎫️tickets"))).toBe(cold);expect(readFileSync(join(run.overlay,".🧬semio/🦑️repo/other/⚡️cache/keep"),"utf8")).toBe("kept");expect(readFileSync(join(run.overlay,"✏️s/other/⚡️cache/keep"),"utf8")).toBe("kept");return {status:0,output:"ok"};}};
  writeFileSync(join(stage,"stage.json"),"{}");await expect(stageCargoV1(request,ports as never)).rejects.toThrow("ambiguous stage inputs");expect(calls).toBe(0);rmSync(join(stage,"stage.json"));
  const result=await stageCargoV1(request,ports as never);expect(result.status).toBe("passed");expect(calls).toBe(1);expect(readFileSync(join(root,path),"utf8")).toBe(before);expect(()=>readFileSync(join(result.overlay,path))).toThrow();
  const output:string[]=[];expect(await runStageCliV1(root,["cargo",stage,"--","check","--manifest-path","✏️s/Cargo.toml"],{},line=>output.push(line),{run:ports as never,notice:()=>{}})).toBe(0);expect(calls).toBe(2);
  const cold=await stageCargoV1({...request,environment:{SEMIO_LAND_RUST_DOOR:"overlay"}},ports as never);expect(cold.status).toBe("passed");expect(calls).toBe(3);
  const switching={...ports,build:async(_root:string,overlay:string)=>{mkdirSync(overlay,{recursive:true});rmSync(join(root,".🧬semio/🦑️repo/⚡️cache/implementation"),{recursive:true});}};
  await expect(stageCargoV1(request,switching as never)).rejects.toThrow("patch live door changed");expect(calls).toBe(3);
  expect(()=>stageCargoSpawnV1({root,overlay:result.overlay,arguments:["check"],store:"shared",configuration:"prototype",environment:{},requireLiveDoor:true},"repo")).toThrow("patch live door changed");
  mkdirSync(join(root,".🧬semio/🦑️repo/⚡️cache/implementation"));
  mkdirSync(result.overlay,{recursive:true});writeFileSync(join(result.overlay,"keep"),"owner");await expect(stageCargoV1(request,ports as never)).rejects.toThrow();expect(readFileSync(join(result.overlay,"keep"),"utf8")).toBe("owner");rmSync(result.overlay,{recursive:true});
  let inserted=false;const race={...request,notice:(line:string)=>{if(line.startsWith("[stage] full walk")){mkdirSync(result.overlay+".real");writeFileSync(join(result.overlay+".real","keep"),"foreign");inserted=true;}}};
  await expect(stageCargoV1(race,ports as never)).rejects.toThrow();expect(inserted).toBe(true);expect(readFileSync(join(result.overlay+".real","keep"),"utf8")).toBe("foreign");expect(calls).toBe(3);rmSync(result.overlay+".real",{recursive:true});
  let driftOverlay="";const drifting={...ports,build:async(_root:string,overlay:string)=>{driftOverlay=overlay;mkdirSync(overlay,{recursive:true});writeFileSync(join(root,path),"drift\n");}};
  await expect(stageCargoV1(request,drifting as never)).rejects.toThrow();expect(()=>readFileSync(join(driftOverlay,path))).toThrow();expect(calls).toBe(3);writeFileSync(join(root,path),before);
  const stop=new AbortController();let cancelledOverlay="";
  const cancelling={...ports,build:async(_root:string,overlay:string)=>{cancelledOverlay=overlay;mkdirSync(overlay,{recursive:true});stop.abort();}};
  await expect(stageCargoV1({...request,signal:stop.signal},cancelling as never)).rejects.toThrow();expect(()=>readFileSync(join(cancelledOverlay,path))).toThrow();expect(existsSync(cancelledOverlay+".real")).toBe(false);expect(calls).toBe(3);
  const replacedStop=new AbortController();let replacedOverlay="";
  const replaced={...ports,build:async(_root:string,overlay:string)=>{replacedOverlay=overlay;mkdirSync(overlay,{recursive:true});renameSync(overlay+".real",overlay+".other");mkdirSync(overlay+".real");writeFileSync(join(overlay+".real","keep"),"foreign");replacedStop.abort();}};
  await expect(stageCargoV1({...request,signal:replacedStop.signal},replaced as never)).rejects.toThrow("patch real identity changed");expect(readFileSync(join(replacedOverlay+".real","keep"),"utf8")).toBe("foreign");expect(calls).toBe(3);
  rmSync(replacedOverlay+".real",{recursive:true});rmSync(replacedOverlay+".other",{recursive:true});
  writeFileSync(join(root,path),"drift\n");await expect(stageCargoV1(request,ports as never)).rejects.toThrow();expect(calls).toBe(3);
 } finally {rmSync(dir,{recursive:true,force:true});}
});


test("patch cargo rejects escaped, duplicate, symlinked and trailing manifests",()=>{
 const dir=mkdtempSync(join(tmpdir(),"patch-manifest-"));try{
  mkdirSync(join(dir,"s"));writeFileSync(join(dir,"s/Cargo.toml"),"[workspace]\n");
  expect(patchCargoArgumentsV1(dir,["check","--manifest-path","s/Cargo.toml"])).toEqual(["check","--manifest-path",join(dir,"s/Cargo.toml")]);
  for(const args of [["check","--manifest-path","../Cargo.toml"],["check","--manifest-path","/tmp/Cargo.toml"],["check","--manifest-path","s/Cargo.toml","--manifest-path=s/Cargo.toml"],["test","--","--manifest-path=s/Cargo.toml"],["check","--manifest-path","s/./Cargo.toml"]])expect(()=>patchCargoArgumentsV1(dir,args)).toThrow();
  symlinkSync(join(dir,"s"),join(dir,"link"));expect(()=>patchCargoArgumentsV1(dir,["check","--manifest-path","link/Cargo.toml"])).toThrow();
 }finally{rmSync(dir,{recursive:true,force:true});}
});


test("the exact omission paths agree with the neutral fixture and independent SQLite",()=>{
 const db=new Database(":memory:");try{
  const query=db.query("select exists(select 1 from json_each(?) where value=?) as excluded");
  for(const row of fixture.omissionCases){const got=(STAGE_RUN_PROTOCOL_V1.patchLiveOmit as readonly string[]).includes(row.path);expect(got).toBe(row.omitted);expect(query.get(JSON.stringify(STAGE_RUN_PROTOCOL_V1.patchLiveOmit),row.path)).toEqual({excluded:row.omitted?1:0});}
 }finally{db.close();}
});


test("read-only pinned inputs refuse duplicate, overlap, escapes, links and drift",()=>{
 const dir=mkdtempSync(join(tmpdir(),"patch-input-")),root=join(dir,"root"),stage=join(dir,"stage"),overlay=join(dir,"overlay"),{path,before,after,patch}=fixture;
 try{
  mkdirSync(join(root,"✏️s"),{recursive:true});mkdirSync(join(overlay,"✏️s"),{recursive:true});mkdirSync(stage);writeFileSync(join(root,path),before);writeFileSync(join(root,"✏️s/house.json"),"house");writeFileSync(join(overlay,"✏️s/house.json"),"house");writeFileSync(join(overlay,path),after);writeFileSync(join(stage,"input.patch"),patch);
  const descriptor={version:1,lane:"ifc",patch:"input.patch",patchSha256:hash(patch),files:[{path,pre:hash(before),post:hash(after)}],inputs:[{path:"✏️s/house.json",sha256:hash("house")}]};
  const save=()=>writeFileSync(join(stage,"patch-stage.json"),JSON.stringify(descriptor));save();
  const actual=readPatchStageV1(root,stage,readLandPolicyV1());expect(actual.changeset.entries.map(row=>row.path)).toEqual([path]);actual.verify();actual.verifyInputs(overlay);
  writeFileSync(join(overlay,"✏️s/house.json"),"stale");expect(()=>actual.verifyInputs(overlay)).toThrow("input");writeFileSync(join(overlay,"✏️s/house.json"),"house");
  writeFileSync(join(root,"✏️s/house.json"),"drift");expect(()=>actual.verify()).toThrow("input");expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow("input");writeFileSync(join(root,"✏️s/house.json"),"house");
  descriptor.inputs.push({...descriptor.inputs[0]!});save();expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow();descriptor.inputs.pop();
  descriptor.inputs[0]!.path=path;save();expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow();descriptor.inputs[0]!.path="../house";save();expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow();
  if(existsSync(join(root,"✏️s/A.rs"))){descriptor.inputs[0]!.path="✏️s/A.rs";descriptor.inputs[0]!.sha256=hash(before);save();expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow("identity");}
  descriptor.inputs[0]!.path="✏️s/house.json";descriptor.inputs[0]!.sha256=hash("house");save();rmSync(join(root,"✏️s/house.json"));linkSync(join(root,path),join(root,"✏️s/house.json"));expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow();rmSync(join(root,"✏️s/house.json"));symlinkSync(join(dir,"outside"),join(root,"✏️s/house.json"));expect(()=>readPatchStageV1(root,stage,readLandPolicyV1())).toThrow();
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("pinned input set rules match the SQLite relational oracle",()=>{
 const db=new Database(":memory:");try{for(const row of inputsFixture.cases){const got=db.query("select (not exists(select value from json_each(?) group by value having count(*)>1) and not exists(select 1 from json_each(?) a join json_each(?) b on a.value=b.value)) as ok").get(JSON.stringify(row.inputs),JSON.stringify(row.inputs),JSON.stringify(row.files)) as {ok:number};expect(Boolean(got.ok)).toBe(row.valid);}}finally{db.close();}
});


test("patch cargo checks the actual overlaid pinned file before invoking cargo",async()=>{
 const dir=mkdtempSync(join(tmpdir(),"patch-input-overlay-")),root=join(dir,"root"),stage=join(dir,"stage"),{path,before,after,patch}=fixture;
 try{
  mkdirSync(join(root,"✏️s"),{recursive:true});mkdirSync(stage);writeFileSync(join(root,path),before);writeFileSync(join(root,"✏️s/house.json"),"house");writeFileSync(join(root,"✏️s/Cargo.toml"),"[workspace]\n");writeFileSync(join(stage,"input.patch"),patch);writeFileSync(join(stage,"patch-stage.json"),JSON.stringify({version:1,lane:"ifc",patch:"input.patch",patchSha256:hash(patch),files:[{path,pre:hash(before),post:hash(after)}],inputs:[{path:"✏️s/house.json",sha256:hash("house")}]}));
  let overlay="",calls=0,damaged=false;const request={root,directory:stage,files:["check","--manifest-path","✏️s/Cargo.toml"],language:"en" as const,environment:{},notice:(line:string)=>{if(line.startsWith("[stage] overlay up to date")&&!damaged){writeFileSync(join(overlay,"✏️s/house.json"),"drift");damaged=true;}}};
  const ports={rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(dir,"base"),policy:readLandPolicyV1(),build:async(_root:string,path:string)=>{overlay=path;mkdirSync(path,{recursive:true});},cargo:async()=>{calls++;return {status:0,output:"ok"};}};
  await expect(stageCargoV1(request,ports as never)).rejects.toThrow("stale stage-run.stage.pinned-input-changed");expect(damaged).toBe(true);expect(calls).toBe(0);expect(readFileSync(join(root,"✏️s/house.json"),"utf8")).toBe("house");expect(existsSync(overlay)).toBe(false);
  const result=await stageCargoV1({...request,notice:()=>{}},ports as never);expect(result.status).toBe("passed");expect(calls).toBe(1);
  writeFileSync(join(root,"✏️s/house.json"),"drift");
  for(const [language,expected] of [["en","Pinned stage input changed: ✏️s/house.json"],["de","Fixierte Stage-Eingabe geändert: ✏️s/house.json"]] as const){
   const notices:string[]=[],output:string[]=[];
   const status=await runStageCliV1(root,["cargo",stage,"--language",language,"--","--version"],{},line=>output.push(line),{run:ports as never,notice:line=>notices.push(line)});
   expect(status).toBe(2);expect(notices).toEqual([expected]);expect(output).toEqual([]);expect(calls).toBe(1);
  }
 }finally{rmSync(dir,{recursive:true,force:true});}
});
