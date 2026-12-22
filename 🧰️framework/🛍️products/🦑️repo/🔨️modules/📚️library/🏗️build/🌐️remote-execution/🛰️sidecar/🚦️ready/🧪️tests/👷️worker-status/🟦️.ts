import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {READY_STAGES_V1,createReadyPortsV1,readyStageCommandV1} from "../../🟦️.ts";
import {readySourceRootPathsV1} from "../../📂️source-roots/🟦️.ts";

const worker="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status",checkout=((start:string)=>{let at=start;while(!existsSync(join(at,"global.json")))at=dirname(at);return at;})(import.meta.dir);

/** 👷️ The worker status service installs itself on every worker: the stage `worker-status` runs the script of the module through the installed `repo` after the dependencies stage, because the script resolves packages of the dependency store, and right after the stage `fleet-host`, because its macOS install refuses without the signed host, and its inputs are the sources of the module, so every change reinstalls it. */
test("the worker status stage runs the module script's install after dependencies, right after the fleet host",()=>{
 const names=READY_STAGES_V1.map(stage=>stage.name),stage=READY_STAGES_V1.find(row=>row.name==="worker-status")!;
 expect(names.indexOf("worker-status")).toBeGreaterThan(names.indexOf("dependencies"));expect(names.indexOf("worker-status")).toBe(names.indexOf("fleet-host")+1);
 expect(stage.kind).toBe("repo");expect(stage.arguments).toEqual([`${worker}/📜️script.ts`,"install"]);expect(stage.sourceRoots).toEqual([worker]);
 const command=readyStageCommandV1(stage,"/w","/h",{SEMIO_LANGUAGE:"de",PATH:""});
 if(command!==undefined){expect(command.args).toEqual(stage.arguments);expect(command.env.SEMIO_LANGUAGE).toBe("de");}
});

test("the sources of the module are the inputs, tests are not, and an independent walk agrees",()=>{
 const ours=readySourceRootPathsV1(checkout,[worker]);
 for(const file of["📜️script.ts","🍎️macos/WorkerStatus.swift","🍎️macos/🟦️.ts","🐧️linux/🟦️.ts","🪟️windows/Install.ps1","🪟️windows/🟦️.ts","🟨️status.mjs"])expect(ours).toContain(`${worker}/${file}`);
 expect(ours.filter(path=>path.includes("🧪️"))).toEqual([]);
 const other=spawnSync("python3",["-I","-c","import os,sys\nroot,base=sys.argv[1:3]\nout=[]\nfor d,ds,fs in os.walk(os.path.join(root,base)):\n ds[:]=[x for x in ds if not x.startswith('🧪️') and x not in ('node_modules','target','.cache','.git','🗑️generated')]\n out+=[os.path.relpath(os.path.join(d,f),root) for f in fs if not f.startswith('🧪️')]\nprint('\\n'.join(sorted(out)))",checkout,worker],{encoding:"utf8"});
 expect(other.stdout.trim().split("\n")).toEqual([...ours]);
});

test("a change of a module source moves the digest of the worker status stage and of no other",async()=>{
 const root=mkdtempSync(join(tmpdir(),"ready-worker-status-"));
 try{
  const write=(path:string,text:string)=>{const file=join(root,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
  write(`${worker}/📜️script.ts`,"one");write(`${worker}/🍎️macos/WorkerStatus.swift`,"one");write(`${worker}/🧪️status.test.ts`,"one");
  const ports=await createReadyPortsV1({root,environment:{},origin:"fixture",group:undefined,say:()=>{}});
  const moved=async(path:string)=>{const before=await ports.digests();write(path,"two");const after=await ports.digests();return after.stages.filter((stage,index)=>stage.digest!==before.stages[index]?.digest).map(stage=>stage.name);};
  expect(await moved(`${worker}/🍎️macos/WorkerStatus.swift`)).toEqual(["worker-status"]);
  expect(await moved(`${worker}/📜️script.ts`)).toEqual(["worker-status"]);
  expect(await moved(`${worker}/🧪️status.test.ts`)).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
