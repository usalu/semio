import{expect,test}from"bun:test";
import{mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{createReadyPortsV1,type ReadyStageV1}from"../../🟦️.ts";

/** 🔌️ Contract: a worker whose root lock and manifests disagree keeps the digest its dependencies stage last passed for (so the stage stays current), follows the live pair again once they agree, and says both in English and German.
 * @see ../🧬️schema/🔣️.json */
const stage:ReadyStageV1={name:"dependencies",kind:"repo",arguments:["--help"],timeoutMilliseconds:1000,inputs:["bun.lock","package.json"],bootstrapInput:false,dependencyInputs:true};
const lock=(names:readonly string[])=>JSON.stringify({lockfileVersion:1,workspaces:{"":{name:"r",...names.length===0?{}:{dependencies:Object.fromEntries(names.map(name=>[name,"1"]))}}},packages:{}});
const manifest=(names:readonly string[])=>JSON.stringify({name:"r",dependencies:Object.fromEntries(names.map(name=>[name,"1"]))});
const pause=(ms:number)=>new Promise<void>(resolve=>setTimeout(resolve,ms));

test("the dependencies stage holds its last passed digest while the pair disagrees and follows the pair when it agrees",async()=>{
 const root=mkdtempSync(join(tmpdir(),"ready-lock-hold-")),lines:string[]=[];
 try{
  writeFileSync(join(root,"package.json"),manifest(["x"]));writeFileSync(join(root,"bun.lock"),lock(["x"]));
  const ports=await createReadyPortsV1({root,environment:{},origin:"fixture",group:undefined,stages:[stage],say:line=>{lines.push(line);}});
  ports.state.write({...ports.state.read(),stages:{dependencies:{digest:(await ports.digests()).stages[0]!.digest,doneMs:1}}});
  await pause(3100);
  writeFileSync(join(root,"package.json"),manifest(["x","y"]));
  expect((await ports.digests()).stages[0]!.digest).toBe(ports.state.read().stages.dependencies!.digest);
  expect(lines.some(line=>line.includes("keeps its last good installation")&&line.includes("behält ihre letzte gute Installation"))).toBe(true);
  writeFileSync(join(root,"bun.lock"),lock(["x","y"]));
  await pause(3100);
  expect((await ports.digests()).stages[0]!.digest).not.toBe(ports.state.read().stages.dependencies!.digest);
  expect(lines.some(line=>line.includes("agree again")&&line.includes("wieder einig"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
},20000);

test("a worker whose dependencies stage never passed follows the live pair",async()=>{
 const root=mkdtempSync(join(tmpdir(),"ready-lock-cold-"));
 try{
  writeFileSync(join(root,"package.json"),manifest(["x","y"]));writeFileSync(join(root,"bun.lock"),lock(["x"]));
  const ports=await createReadyPortsV1({root,environment:{},origin:"fixture",group:undefined,stages:[stage],say:()=>{}}),first=(await ports.digests()).digest;
  writeFileSync(join(root,"package.json"),manifest(["x","y","z"]));
  await pause(3100);
  expect((await ports.digests()).digest).not.toBe(first);
 }finally{rmSync(root,{recursive:true,force:true});}
},20000);
