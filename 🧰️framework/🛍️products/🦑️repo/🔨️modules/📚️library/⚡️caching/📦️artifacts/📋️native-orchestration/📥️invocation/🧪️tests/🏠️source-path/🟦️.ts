import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {callerSourceCommandArgumentsV1,callerSourcePathV1} from "../../🟦️.ts";
import {laneHeldPathV1} from "../../🧊️frozen-origin/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {runNxCommandSourceV1} from "../../../../../🚀️bootstrap/🔌️nx-plugin/📤️arguments/🟦️.ts";
import {semioLocalExecutorV1} from "../../../../../../🏗️build/🔧️tools/🐙️semio/🚀️exec/🟦️.ts";
import {SemioStoreV1} from "../../../../../../🏗️build/🔧️tools/🐙️semio/🗄️store/🟦️.ts";
import {runSemioTasksV1} from "../../../../../../🏗️build/🔧️tools/🐙️semio/🏁️scheduler/🟦️.ts";
import {checkStoreReceiptFileV1,storeReceiptOutputV1} from "../../../../../../🏗️build/🧾️store-receipt/🟨️.mjs";

const snapshot=resolve("/tmp/semio-snapshot-lane/source-1"),live=resolve("/tmp/semio-live-root"),foreign=resolve("/tmp/semio-other-root");

/** 📸️ A snapshot caller reads the same place of its snapshot for every path of the live checkout. */
test("a live path maps to the snapshot, the snapshot, foreign paths and live callers stay",()=>{
 const caller={workspaceRoot:snapshot,originalRoot:live};
 expect(callerSourcePathV1(caller,live)).toBe(snapshot);
 expect(callerSourcePathV1(caller,join(live,"🧰️framework","Cargo.toml"))).toBe(join(snapshot,"🧰️framework","Cargo.toml"));
 expect(callerSourcePathV1(caller,join(snapshot,"a"))).toBe(join(snapshot,"a"));
 expect(callerSourcePathV1(caller,foreign)).toBe(foreign);
 expect(callerSourcePathV1(caller,live+"-sibling")).toBe(live+"-sibling");
 expect(callerSourcePathV1({workspaceRoot:live},join(live,"a"))).toBe(join(live,"a"));
 expect(callerSourcePathV1({workspaceRoot:live,originalRoot:live},join(live,"a"))).toBe(join(live,"a"));
});

/** 🚪️ Nx names the live checkout as its root; the command of a snapshot invocation still runs in the snapshot and its workspace variable names the snapshot. */
test("the Nx command runner executes a snapshot invocation in the snapshot, not in the live project directory",async()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"semio-source-path-"))),lane=join(base,"lane"),original=join(base,"live"),directory=join(base,"commands"),previous=process.cwd();
 for(const root of [lane,original])mkdirSync(join(root,"project"),{recursive:true});mkdirSync(directory);
 const out=join(base,"out.json"),envelope=createScriptProcessEnvelope({version:1,owner:"nx-source-path",maximumElapsedMilliseconds:30000},{workspaceRoot:lane,originalRoot:original},Date.now()),wire=JSON.stringify(envelope);
 const command="bun -e "+JSON.stringify(`require("node:fs").writeFileSync(${JSON.stringify(out)},JSON.stringify({cwd:process.cwd(),root:process.env.SEMIO_WORKSPACE_ROOT}))`);
 const image=JSON.stringify({version:1,invocation:createHash("sha256").update(wire).digest("hex"),command}),digest=createHash("sha256").update(image).digest("hex");
 writeFileSync(join(directory,digest+".json"),image);
 try{
  process.chdir(join(original,"project"));
  await withScriptProcessEnvelope(envelope,()=>runNxCommandSourceV1([digest],{...process.env,SEMIO_NX_COMMAND_DIRECTORY:directory,SEMIO_SCRIPT_PROCESS_INVOCATION:wire,SEMIO_WORKSPACE_ROOT:original}));
  expect(JSON.parse(require("node:fs").readFileSync(out,"utf8"))).toEqual({cwd:join(lane,"project"),root:lane});
 }finally{process.chdir(previous);rmSync(base,{recursive:true,force:true});}
},60000);

/** 🐙️ The native task body follows the same issued caller source as the Nx command runner. */
test("the semio executor runs a snapshot caller in its snapshot with the snapshot workspace",async()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"semio-native-source-"))),lane=join(base,"lane"),original=join(base,"live");
 for(const root of [lane,original])mkdirSync(join(root,"project"),{recursive:true});
 const caller={workspaceRoot:lane,originalRoot:original},output:string[]=[],environment={...process.env,SEMIO_WORKSPACE_ROOT:original};
 const execute=semioLocalExecutorV1(original,()=>environment,process.execPath,async(_task,body)=>body({...environment}),path=>callerSourcePathV1(caller,path));
 const task={id:"p:t",project:"p",target:"t",label:"t",dependencies:[],args:[],root:"project",definition:{execution:{kind:"command",cwd:"project",program:process.execPath,args:["-e","process.stdout.write(JSON.stringify({cwd:process.cwd(),root:process.env.SEMIO_WORKSPACE_ROOT}))"]}}} as never;
 try{expect((await execute(task,new AbortController().signal,chunk=>output.push(chunk))).exitCode).toBe(0);expect(JSON.parse(output.join(""))).toEqual({cwd:join(lane,"project"),root:lane});}finally{rmSync(base,{recursive:true,force:true});}
},60000);

/** 🧾️ Snapshot outputs and receipts replay in the source while the receipt observes the original machine store. */
test("semio captures and restores snapshot outputs and receipts while preserving the original store",async()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"semio-replay-"))),lane=join(base,"lane"),original=join(base,"live"),artifact=join(original,"artifact"),caller={workspaceRoot:lane,originalRoot:original};
 for(const root of [lane,original])mkdirSync(join(root,"project",".🧾️store"),{recursive:true});writeFileSync(artifact,"machine");
 const receiptOutput=storeReceiptOutputV1("build"),receipt=join(lane,"project",".🧾️store","build.json"),output=join(lane,"project","out.txt"),moduleUrl=new URL("../../../../../../🏗️build/🧾️store-receipt/🟨️.mjs",import.meta.url).href;
 const code=`const f=await import("node:fs");f.writeFileSync("out.txt","snapshot");const m=await import(${JSON.stringify(moduleUrl)});await m.recordStoreContentV1({workspaceRoot:${JSON.stringify(original)},paths:[${JSON.stringify(artifact)}]});`;
 const graph={version:1,projects:{p:{name:"p",root:"project",targets:{build:{cache:true,inputs:[],outputs:["{projectRoot}/out.txt",receiptOutput],execution:{kind:"command",cwd:"project",program:process.execPath,args:["-e",code]}}}}},dependencies:[]} as never;
 const environment={...process.env,SEMIO_WORKSPACE_ROOT:original,SEMIO_TASK_PROJECT:"p",SEMIO_TASK_TARGET:"build"},sourcePath=(path:string)=>callerSourcePathV1(caller,path),execute=semioLocalExecutorV1(original,()=>environment,process.execPath,async(_task,body)=>body({...environment}),sourcePath),store=new SemioStoreV1(join(original,"cache"));let runs=0;
 const ports={workspace:sourcePath(original),store,inventory:async()=>[],execute:async(...args:Parameters<typeof execute>)=>{runs++;return execute(...args);},environment:{},now:Date.now,write:()=>{}};
 try{const first=await runSemioTasksV1(graph,{tasks:["p:build"]},ports,{signal:new AbortController().signal});expect(first.exitCode).toBe(0);expect(runs).toBe(1);expect((await checkStoreReceiptFileV1(original,receipt)).state).toBe("valid");rmSync(output);rmSync(receipt);const second=await runSemioTasksV1(graph,{tasks:["p:build"]},ports,{signal:new AbortController().signal});expect(second.exitCode).toBe(0);expect(second.tasks[0]!.status).toBe("restored");expect(runs).toBe(1);expect(require("node:fs").readFileSync(output,"utf8")).toBe("snapshot");expect((await checkStoreReceiptFileV1(original,receipt)).state).toBe("valid");expect(require("node:fs").readFileSync(artifact,"utf8")).toBe("machine");}finally{rmSync(base,{recursive:true,force:true});}
},60000);

/** 🛤️ A script baked while a graph host stood in another run's lane runs in the caller's own source. */
test("a script baked below a foreign source snapshot lane of the original runs in the caller's own source",()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"semio-lane-held-"))),live=join(base,"live"),other=join(base,"other-live"),held=join(base,"s","repo-2"),own=join(base,"s","repo"),script=join("🧰️framework","a","📜️script.ts");
 try{
  for(const root of [live,other,held,own])mkdirSync(join(root,"🧰️framework","a"),{recursive:true});
  writeFileSync(held+".receipt.json",JSON.stringify({version:1,mode:"digest",liveRoot:live,snapshotRoot:held}));
  writeFileSync(own+".receipt.json",JSON.stringify({version:1,mode:"root",liveRoot:live,snapshotRoot:own}));
  expect(laneHeldPathV1(live,join(held,script))).toBe(join(live,script));
  expect(laneHeldPathV1(live,join(own,script))).toBe(join(live,script));
  expect(laneHeldPathV1(live,join(live,script))).toBe(join(live,script));
  expect(laneHeldPathV1(other,join(held,script)),"a lane of another checkout stays").toBe(join(held,script));
  expect(laneHeldPathV1(live,join(base,"elsewhere",script))).toBe(join(base,"elsewhere",script));
  const run=(caller:object,path:string)=>callerSourceCommandArgumentsV1(caller,"repo",[path,"build"]);
  expect(run({workspaceRoot:live},join(held,script)),"a digest caller runs on its live tree").toEqual([join(live,script),"build"]);
  expect(run({workspaceRoot:own,originalRoot:live},join(held,script)),"a root caller runs in its own lane").toEqual([join(own,script),"build"]);
  expect(run({workspaceRoot:own,originalRoot:live},join(own,script))).toEqual([join(own,script),"build"]);
  expect(run({workspaceRoot:live},join(live,script))).toEqual([join(live,script),"build"]);
  expect(run({workspaceRoot:live},join(other,script)),"a foreign checkout stays").toEqual([join(other,script),"build"]);
  expect(callerSourceCommandArgumentsV1({workspaceRoot:live},"git",[join(held,script)])).toEqual([join(held,script)]);
 }finally{rmSync(base,{recursive:true,force:true});}
});
