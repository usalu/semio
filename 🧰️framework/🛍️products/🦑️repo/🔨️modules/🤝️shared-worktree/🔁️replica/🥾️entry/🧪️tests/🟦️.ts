import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {Database} from "bun:sqlite";
import {chmodSync,copyFileSync,cpSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,statSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {basename,dirname,extname,join} from "node:path";
import {codeDigestV1} from "../../../🩺️attest/🟦️.ts";
import {sealCodeV1} from "../../../🛡️resilience/🟦️.ts";
import {applyQueue,closeReplicaV1,followOnceV1,joinV1,openReplicaV1,publishOnceV1,runV1,seedV1,type ReplicaEventV1,type ReplicaOptionsV1} from "../../🟦️.ts";
import {bootChannelPolicyV1,diskPressureV1,freeDiskInBackgroundV1,lockHolderV1,clearReplicaTmpV1,startWatchdogV1,bootProgressV1,selfTestScaleV1,pruneRunsV1,selectRunFoldersV1,restoreGateV1,pruneSnapshots,recordBootFaultV1,adoptNativeV1,bootChannelV1,gateNativeV1,refreshGateV1,limitsV1,nativeEngineV1,nativePublicationV1,nativeRecordsV1,nativeSourceDigestsV1,nativeUpgradeV1,publishBootstrapV1,publishNativeV1,stageNativeV1,upgradeNativeFromStoreV1} from "../🟨️.mjs";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import nativeSchema from "../../🔄️native/🧬️schema/🔣️.json" with {type:"json"};
import nativeFixture from "../../🔄️native/🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import {admitEntryScriptV1,entryDirectoryV1,entryGuardedV1,entryScriptPathV1,maintainEntryV1,migrateAgentV1,readEntryStateV1,requireEntryShapeV1} from "../🟦️.ts";

setDefaultTimeout(180_000);
const sourceDirectory=join(import.meta.dirname,".."),trampoline=join(sourceDirectory,"..","📜️script.ts"),supervisorFile=join(sourceDirectory,"..","🛟️supervisor","🟦️.ts");
const relative="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree";
const scratch:string[]=[],running:Bun.Subprocess[]=[];
const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`entry-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const proc of running)try{proc.kill("SIGKILL");}catch{}for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const put=(root:string,path:string,text:string):void=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
const sha=(data:string|Uint8Array):string=>createHash("sha256").update(data).digest("hex");
const until=async(condition:()=>boolean|Promise<boolean>,milliseconds=30_000):Promise<void>=>{const end=Date.now()+milliseconds;while(!await condition()){if(Date.now()>end)throw Error("Timed out");await Bun.sleep(20);}};
const fixture=JSON.parse(readFileSync(join(import.meta.dirname,"🧫️fixtures","🔣️.json"),"utf8")) as {directories:{platform:string;home:string;env:Record<string,string>;expected:string}[];hashes:{text:string;sha256:string}[];decisions:{name:string;installed:number|null;source:number;identical:boolean;damaged:boolean;selfTestBroken:boolean;expected:string}[];guards:{name:string;source:string;admitted:boolean}[];reloads:{name:string;pid:"matching"|"different";token:"matching"|"different"|"absent"}[]};
const readerInstalled="💽️statfs/🟨️.mjs",readerSource=join(sourceDirectory,"..","..","..","..","..","..","🔨️modules","🏃️process","🆓️free-space","📖️statfs-reader","🟨️.mjs");
const program=readdirSync(sourceDirectory).find(name=>extname(name)===".mjs")!;
const cleanEnvironment=(extra:Record<string,string>={}):Record<string,string>=>{const environment:Record<string,string>={};for(const [name,value] of Object.entries(process.env))if(value!==undefined&&!name.startsWith("SEMIO_FLEET_")&&name!=="SEMIO_WORKSPACE_ROOT")environment[name]=value;return {...environment,...extra};};

const makeSource=(directory:string,options:Readonly<{version?:number;variant?:string;broken?:boolean}>={}):string=>{
 mkdirSync(directory,{recursive:true});
 for(const name of readdirSync(sourceDirectory)){
  if(![".mjs",".sh",".ps1"].includes(extname(name)))continue;
  let text=readFileSync(join(sourceDirectory,name),"utf8");
  if(extname(name)===".mjs"){
   if(options.version!==undefined)text=text.replace(/export const bootVersionV1=\d+;/u,`export const bootVersionV1=${options.version};`);
   if(options.variant!==undefined)text+=`\n// ${options.variant}\n`;
   if(options.broken===true){expect(text).toContain("process.on(\"SIGTERM\",()=>{process.exit(0);});");text=text.replace("process.on(\"SIGTERM\",()=>{process.exit(0);});","process.on(\"SIGTERM\",()=>{process.exit(9);});");}
  }
  writeFileSync(join(directory,name),text);
 }
 mkdirSync(join(directory,"💽️statfs"),{recursive:true});copyFileSync(readerSource,join(directory,...readerInstalled.split("/")));
 return join(directory,program);
};
const installWith=(source:string,entry:string,worktree:string,store:string|null,...extra:string[]):{status:number;result:{action:string;reason?:string}}=>{
 const done=Bun.spawnSync([process.execPath,source,"install","--worktree",worktree,...store===null?[]:["--store",store],...extra],{env:cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_ENTRY_SELFTEST_SCALE:"10"}),stdout:"pipe",stderr:"pipe"});
 const out=done.stdout.toString().trim().split("\n").filter(line=>line.startsWith("{")).pop();
 return {status:done.exitCode??-1,result:out===undefined?{action:"none",reason:done.stderr.toString()}:JSON.parse(out) as {action:string;reason?:string}};
};

const workingSupervisor=`import {mkdirSync,writeFileSync} from "node:fs";\nimport {join} from "node:path";\nif(process.argv.includes("--boot-child")){\nconst root=process.env.SEMIO_FLEET_BOOT_ROOT;\nmkdirSync(join(root,".cache","f","boot"),{recursive:true});\nwriteFileSync(join(root,"ran.txt"),process.env.SEMIO_FLEET_BOOT_SOURCE+" "+(process.env.SEMIO_FLEET_BOOT_BASE??""));\nwriteFileSync(join(root,".cache","f","boot","ready.json"),JSON.stringify({pid:process.pid,waiting:false}));\nprocess.on("SIGTERM",()=>{process.exit(0);});\nsetInterval(()=>{},1000);\n}\n`;
const failingSupervisor="import \"./does-not-exist.ts\";\nexport const x=1;\n";
const writeSnapshot=(codeDirectory:string,seed:string,body:string,tamper=false,createdMs=Date.now()):string=>{
 const digest=sha(seed),directory=join(codeDirectory,digest),path=`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`;
 put(directory,`files/${path}`,tamper?`${body}// tampered\n`:body);
 writeFileSync(join(directory,"sealed.json"),JSON.stringify({version:1,digest,createdMs,moduleRoot:relative,files:[{path,bytes:Buffer.byteLength(body),sha256:sha(body)}]}));
 return digest;
};

type Sandbox=Readonly<{base:string;repo:string;entry:string;store:string;source:string}>;
const sandbox=(label:string,options:Readonly<{supervisor?:string|null;script?:string;store?:boolean;worktree?:boolean}>={}):Sandbox=>{
 const base=temp(label),repo=join(base,"wt"),entry=join(base,"entry"),store=join(base,"store");
 if(options.worktree!==false){
  if(options.supervisor!==null)put(repo,`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`,options.supervisor??workingSupervisor);
  put(repo,`${relative}/🔁️replica/📜️script.ts`,options.script??"export const fine=1;\n");
  put(repo,".cache/f/machine.json",JSON.stringify({version:1,originId:"w1",groupId:"g1",storeRoot:store,key:"0".repeat(32)}));
 }
 if(options.store===true)mkdirSync(join(store,"v1","bootstrap","code"),{recursive:true});
 const source=makeSource(join(base,"src"));
 const installed=installWith(source,entry,repo,store);
 expect(installed.result.action,installed.result.reason).toBe("installed");
 return {base,repo,entry,store,source};
};

const startShim=(box:Sandbox,extra:Record<string,string>={}):{proc:Bun.Subprocess<"ignore","pipe","pipe">;out:()=>string}=>{
 const proc=Bun.spawn(["sh",join(box.entry,"boot.sh"),"run"],{stdout:"pipe",stderr:"pipe",cwd:box.base,env:cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:box.entry,SEMIO_FLEET_ENTRY_EARLY_MS:"5000",SEMIO_FLEET_ENTRY_READY_MS:"20000",SEMIO_FLEET_ENTRY_POLL_MS:"50",SEMIO_FLEET_ENTRY_BACKOFF_MS:"100",SEMIO_FLEET_ENTRY_BACKOFF_MAX_MS:"200",SEMIO_FLEET_ENTRY_GRACE_MS:"3000",SEMIO_FLEET_ENTRY_STORE_MS:"2000",PATH:`${dirname(process.execPath)}:${process.env.PATH??""}`,...extra})});
 running.push(proc);
 let out="";
 void (async()=>{for await(const chunk of proc.stdout)out+=Buffer.from(chunk).toString();})();
 void (async()=>{for await(const chunk of proc.stderr)out+=Buffer.from(chunk).toString();})();
 return {proc,out:()=>out};
};
const stopShim=async(shim:{proc:Bun.Subprocess<"ignore","pipe","pipe">}):Promise<number|null>=>{shim.proc.kill("SIGTERM");const code=await Promise.race([shim.proc.exited,Bun.sleep(15_000).then(()=>"hung" as const)]);if(code==="hung"){shim.proc.kill("SIGKILL");throw Error("the shim did not stop");}return code;};
const ranOf=(box:Sandbox):string=>existsSync(join(box.repo,"ran.txt"))?readFileSync(join(box.repo,"ran.txt"),"utf8"):"";
const phaseOf=(box:Sandbox):string|undefined=>readEntryStateV1(box.entry)?.phase;

const moduleCopy=(label:string):{repo:string;module:string}=>{
 const repo=temp(label),module=join(repo,...relative.split("/")),live=join(import.meta.dirname,"..","..","..","..","..","..","..");
 mkdirSync(join(repo,"🧰️framework","🛍️products","🦑️repo","🔨️modules"),{recursive:true});
 symlinkSync(join(live,"📦️packages"),join(repo,"🧰️framework","📦️packages"));
 const modules=join(import.meta.dirname,"..","..","..","..");
 for(const item of readdirSync(modules))if(item!=="🤝️shared-worktree")symlinkSync(join(modules,item),join(repo,"🧰️framework","🛍️products","🦑️repo","🔨️modules",item));
 symlinkSync(join(live,"🔨️modules"),join(repo,"🧰️framework","🔨️modules"));
 cpSync(join(import.meta.dirname,"..","..",".."),module,{recursive:true,filter:source=>!source.includes("node_modules")});
 return {repo,module};
};

test("the install directory follows the language-agnostic vectors for every operating system, and the digest vectors equal sha256",()=>{
 for(const item of fixture.directories)expect(entryDirectoryV1(item.env,item.platform,item.home)).toBe(item.expected);
 for(const item of fixture.hashes)expect(sha(item.text)).toBe(item.sha256);
 const boot=readFileSync(join(sourceDirectory,program),"utf8");
 expect(boot).toContain("export function entryDirectoryV1(");
 expect(entryDirectoryV1({},"darwin","/Users/x")).not.toContain("Documents");
});

test("provisioning installs the boot program: three files, a manifest that matches the schema and the bytes, a worktree file, and verify agrees",()=>{
 const box=sandbox("install");
 for(const name of ["boot.mjs","boot.sh","boot.ps1",readerInstalled,"worktree","entry.json"])expect(existsSync(join(box.entry,name))).toBe(true);
 expect(readFileSync(join(box.entry,...readerInstalled.split("/")))).toEqual(readFileSync(readerSource));
 const manifest=JSON.parse(readFileSync(join(box.entry,"entry.json"),"utf8")) as {files:Record<string,{sha256:string;bytes:number}>;worktree:string};
 requireEntryShapeV1("EntryManifest",manifest,"manifest");
 for(const [name,item] of Object.entries(manifest.files)){expect(sha(readFileSync(join(box.entry,name)))).toBe(item.sha256);expect(readFileSync(join(box.entry,name)).length).toBe(item.bytes);}
 expect(readFileSync(join(box.entry,"worktree"),"utf8").trim()).toBe(box.repo);
 const verified=Bun.spawnSync([process.execPath,join(box.entry,"boot.mjs"),"verify"],{env:cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:box.entry}),stdout:"pipe"});
 expect(JSON.parse(verified.stdout.toString())).toEqual({ok:true,problems:[]});
 writeFileSync(join(box.entry,"boot.mjs"),`${readFileSync(join(box.entry,"boot.mjs"),"utf8")}\n//x`);
 const damaged=Bun.spawnSync([process.execPath,join(box.entry,"boot.mjs"),"verify"],{env:cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:box.entry}),stdout:"pipe"});
 expect(damaged.exitCode).toBe(1);expect(JSON.parse(damaged.stdout.toString()).problems).toEqual(["boot.mjs differs"]);
});

test("the boot channel names the statfs reader as the schema does, the worktree path of the reader exists and a program without it names the reader in its refusal",async()=>{
 const policy=(schema as {definitions:{BootChannel:{const:{readerFile:string;readerSource:string}}}}).definitions.BootChannel.const;
 expect(bootChannelPolicyV1.readerFile).toBe(policy.readerFile);expect(bootChannelPolicyV1.readerSource).toBe(policy.readerSource);
 expect(readerInstalled).toBe(policy.readerFile);expect(join(sourceDirectory,...policy.readerSource.split("/"))).toBe(readerSource);expect(existsSync(readerSource)).toBe(true);
 const lone=temp("reader-missing");mkdirSync(join(lone,"src"));copyFileSync(join(sourceDirectory,program),join(lone,"src",program));
 const run=Bun.spawnSync([process.execPath,join(lone,"src",program),"verify"],{env:cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:join(lone,"entry")}),stdout:"pipe",stderr:"pipe"});
 expect(run.exitCode).not.toBe(0);expect(run.stderr.toString()).toContain("statfs");
});

test("a scratch worktree never redirects the boot program of the machine, only provisioning takes it over",()=>{
 const box=sandbox("foreign"),other=join(box.base,"other");
 put(other,".cache/f/machine.json","{}");
 const before=readFileSync(join(box.entry,"entry.json"),"utf8");
 const refused=installWith(box.source,box.entry,other,null);
 expect(refused.result.action).toBe("refused-foreign");expect(refused.status).toBe(3);
 expect(readFileSync(join(box.entry,"entry.json"),"utf8")).toBe(before);expect(readFileSync(join(box.entry,"worktree"),"utf8").trim()).toBe(box.repo);
 const taken=installWith(box.source,box.entry,other,null,"--take-over");
 expect(taken.result.action).toBe("current");
 expect(readFileSync(join(box.entry,"worktree"),"utf8").trim()).toBe(other);
 rmSync(join(other,".cache"),{recursive:true,force:true});
 expect(installWith(box.source,box.entry,box.repo,null).result.action).toBe("current");
});

test("update decisions follow the language-agnostic table: newer installs, never a downgrade or a same-version change, a failing self-test refuses, a damaged installation is repaired",()=>{
 for(const item of fixture.decisions){
  const base=temp("decision"),entry=join(base,"entry"),repo=join(base,"wt");
  mkdirSync(repo,{recursive:true});
  if(item.installed!==null){
   const first=makeSource(join(base,"first"),{version:item.installed,variant:item.identical&&item.installed===item.source?undefined:"installed"});
   expect(installWith(first,entry,repo,null).result.action,item.name).toBe("installed");
   if(item.damaged)writeFileSync(join(entry,"boot.mjs"),`${readFileSync(join(entry,"boot.mjs"),"utf8")}\n// damaged\n`);
  }
  const second=makeSource(join(base,"second"),{version:item.source,broken:item.selfTestBroken});
  const before=existsSync(join(entry,"entry.json"))?readFileSync(join(entry,"entry.json"),"utf8"):"",bytes=existsSync(join(entry,"boot.mjs"))?readFileSync(join(entry,"boot.mjs"),"utf8"):"";
  const done=installWith(second,entry,repo,null);
  expect(done.result.action,`${item.name}: ${done.result.reason??""}`).toBe(item.expected);
  if(item.expected.startsWith("refused")){if(before!==""){expect(readFileSync(join(entry,"entry.json"),"utf8")).toBe(before);expect(readFileSync(join(entry,"boot.mjs"),"utf8")).toBe(bytes);}else expect(existsSync(join(entry,"boot.mjs"))).toBe(false);expect(done.status).toBe(3);}
  if(item.expected==="installed"&&item.installed!==null&&!item.damaged)expect(sha(readFileSync(join(entry,"boot.prev.mjs")))).toBe(sha(bytes));
 }
});

test("an update whose self-test fails is refused through the daemon call, leaves the installed program and manifest byte for byte, and a good newer one installs next with the previous kept",async()=>{
 const box=sandbox("refuse"),module=join(box.base,"module");
 const manifestBefore=readFileSync(join(box.entry,"entry.json"),"utf8"),programBefore=readFileSync(join(box.entry,"boot.mjs"),"utf8"),baseVersion=JSON.parse(manifestBefore).bootVersion;
 const place=(directory:string,source:string):void=>{mkdirSync(directory,{recursive:true});for(const name of readdirSync(dirname(source)))if([".mjs",".sh",".ps1"].includes(extname(name)))copyFileSync(join(dirname(source),name),join(directory,name));mkdirSync(join(directory,"💽️statfs"),{recursive:true});copyFileSync(readerSource,join(directory,...readerInstalled.split("/")));};
 place(join(module,"🔁️replica","🥾️entry"),makeSource(join(box.base,"bad"),{version:baseVersion+1,broken:true}));
 const refused=await maintainEntryV1({worktree:box.repo,moduleRoot:module,storeRoot:box.store,entryDirectory:box.entry});
 expect(refused.action).toBe("refused-selftest");expect(refused.reason).toContain("scenario");
 expect(readFileSync(join(box.entry,"entry.json"),"utf8")).toBe(manifestBefore);expect(readFileSync(join(box.entry,"boot.mjs"),"utf8")).toBe(programBefore);
 rmSync(join(module,"🔁️replica","🥾️entry"),{recursive:true});
 place(join(module,"🔁️replica","🥾️entry"),makeSource(join(box.base,"good"),{version:baseVersion+2}));
 const installed=await maintainEntryV1({worktree:box.repo,moduleRoot:module,storeRoot:box.store,entryDirectory:box.entry});
 expect(installed.action).toBe("installed");
 const manifest=JSON.parse(readFileSync(join(box.entry,"entry.json"),"utf8")) as {bootVersion:number;previous:{sha256:string}};
 expect(manifest.bootVersion).toBe(baseVersion+2);expect(manifest.previous.sha256).toBe(sha(programBefore));expect(sha(readFileSync(join(box.entry,"boot.prev.mjs")))).toBe(sha(programBefore));
 const again=await maintainEntryV1({worktree:box.repo,moduleRoot:module,storeRoot:box.store,entryDirectory:box.entry});
 expect(again.action).toBe("current");
 rmSync(join(module,"🔁️replica","🥾️entry"),{recursive:true});
 place(join(module,"🔁️replica","🥾️entry"),makeSource(join(box.base,"old"),{version:2}));
 expect((await maintainEntryV1({worktree:box.repo,moduleRoot:module,storeRoot:box.store,entryDirectory:box.entry})).action).toBe("refused-downgrade");
});

test("the service shim runs the worktree supervisor although the worktree script 📜️script.ts is garbage, and stops on SIGTERM",async()=>{
 const box=sandbox("garbage",{script:"export const x=;\n@@@ not a program\n"});
 const shim=startShim(box);
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running");
 requireEntryShapeV1("EntryState",readEntryStateV1(box.entry),"state");
 expect(shim.proc.exitCode).toBeNull();
 const code=await stopShim(shim);
 expect<unknown>([0,143]).toContain(code);
});


test("a verified graceful worker reload keeps the shim and its detached stage alive, a real stop ends both",async()=>{
 const oracle=new Database(":memory:");
 try{
  for(const row of fixture.reloads){
   const expected=oracle.query("select ?1='matching' and ?2='matching' as reload").get(row.pid,row.token) as {reload:number};
   const outcome=JSON.stringify(row);
   const stageCode='const fs=require("node:fs"),file=process.argv[1],born=Date.now();const timer=setInterval(()=>{if(fs.existsSync(file)||Date.now()-born>12000){clearInterval(timer);fs.writeFileSync(file+".ended",String(process.pid));}},30);';
   const supervisor=`
import {spawn} from "node:child_process";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const root=process.env.SEMIO_FLEET_BOOT_ROOT,boot=join(root,".cache","f","boot"),born=join(root,"first"),stop=join(root,"stop"),stagePath=join(root,"stage");
const fixture=${outcome};
mkdirSync(boot,{recursive:true});
const ready=(pid,token)=>writeFileSync(join(boot,"ready.json"),JSON.stringify({pid,waiting:false,...token===undefined?{}:{reloadToken:token}}));
if(!existsSync(born)){
 writeFileSync(born,String(process.pid));
 if(fixture.pid==="matching"&&fixture.token==="matching"){
  const stage=spawn(process.execPath,["-e",${JSON.stringify(stageCode)},stop],{detached:true,stdio:"ignore"});
  writeFileSync(stagePath,String(stage.pid));stage.unref();
 }
 const token=fixture.token==="matching"?process.env.SEMIO_FLEET_BOOT_RELOAD_TOKEN:fixture.token==="different"?"0".repeat(32):undefined;
 ready(fixture.pid==="matching"?process.pid:process.pid+1,token);
}else{
 ready(process.pid);
 const pid=Number(readFileSync(stagePath,"utf8"));
 process.kill(pid,0);
 writeFileSync(join(root,"adopted"),JSON.stringify({pid,worker:process.pid}));
 const keep=setInterval(()=>{},20);
 process.on("SIGTERM",()=>{writeFileSync(stop,"stop");clearInterval(keep);const joined=setInterval(()=>{if(existsSync(stop+".ended"))clearInterval(joined);},30);});
}`;
   const box=sandbox("r",{supervisor}),shim=startShim(box);
   try{
    if(expected.reload){
     await until(()=>existsSync(join(box.repo,"adopted"))||shim.proc.exitCode!==null,5000);
     expect(shim.proc.exitCode,row.name).toBeNull();
     const rec=JSON.parse(readFileSync(join(box.repo,"adopted"),"utf8"));
     expect(rec.worker).not.toBe(Number(readFileSync(join(box.repo,"first"),"utf8")));
     expect(rec.pid).toBe(Number(readFileSync(join(box.repo,"stage"),"utf8")));
     expect(readEntryStateV1(box.entry)?.attempts.some(item=>item.outcome==="graceful reload")).toBe(true);
     await stopShim(shim);
     expect(readFileSync(join(box.repo,"stop.ended"),"utf8")).toBe(String(rec.pid));
    }else{
     await until(()=>shim.proc.exitCode!==null,5000);
     expect(await shim.proc.exited,row.name).toBe(0);
     expect(existsSync(join(box.repo,"adopted"))).toBe(false);
    }
   }finally{
    if(existsSync(join(box.repo,"stage"))){
     writeFileSync(join(box.repo,"stop"),"stop");
     await until(()=>existsSync(join(box.repo,"stop.ended")),5000);
    }
    if(shim.proc.exitCode===null)await stopShim(shim);
   }
  }
 }finally{oracle.close();}
},60000);


test("the actual replica worker signals a graceful reload only after an issued ready and successful reloading event",async()=>{
 const supervisor=readFileSync(supervisorFile,"utf8"),box=sandbox("r",{supervisor});
 put(box.repo,`${relative}/🛡️resilience/🟦️.ts`,"export const selfCheckV1=async()=>({ok:true}),startRejectionV1=async()=>null;");
 put(box.repo,`${relative}/🩺️attest/🟦️.ts`,"export const codeDigestV1=async()=> 'a'.repeat(64);");
 put(box.repo,`${relative}/🔁️replica/⌨️command/🟦️.ts`,`
import {existsSync,writeFileSync} from "node:fs";
import {join} from "node:path";
export async function runReplicaCommandV1(_args,context){
 if(context.environment.SEMIO_FLEET_BOOT_RELOAD_TOKEN!==undefined||process.env.SEMIO_FLEET_BOOT_RELOAD_TOKEN!==undefined)throw Error("The worker token escaped its boundary");
 const record=join(context.root,"started"),first=!existsSync(record);
 context.write(JSON.stringify({version:1,event:"started"}));
 if(first){
  writeFileSync(record,String(process.pid));
  context.write(JSON.stringify({version:1,event:"restarting"}));
  return {exitCode:0};
 }
 writeFileSync(join(context.root,"next"),String(process.pid));
 await new Promise(done=>{if(context.signal.aborted)done();else context.signal.addEventListener("abort",done,{once:true});});
 return {exitCode:0};
}`);
 const shim=startShim(box);
 try{
  await until(()=>existsSync(join(box.repo,"next"))||shim.proc.exitCode!==null,8000);
  expect(shim.proc.exitCode).toBeNull();
  expect(readFileSync(join(box.repo,"next"),"utf8")).not.toBe(readFileSync(join(box.repo,"started"),"utf8"));
  expect(readEntryStateV1(box.entry)?.attempts.some(item=>item.outcome==="graceful reload")).toBe(true);
 }finally{if(shim.proc.exitCode===null)await stopShim(shim);}
},30000);

test("the installed supervisor replaces its exact child after a proven asynchronous Git progress stall",async()=>{
 const box=sandbox("async-progress",{supervisor:readFileSync(supervisorFile,"utf8")});
 const progress=join(sourceDirectory,"..","💓️progress","🟦️.ts");
 put(box.repo,`${relative}/🛡️resilience/🟦️.ts`,"export const selfCheckV1=async()=>({ok:true}),startRejectionV1=async()=>null;");
 put(box.repo,`${relative}/🩺️attest/🟦️.ts`,"export const codeDigestV1=async()=> 'a'.repeat(64);");
 put(box.repo,`${relative}/🔁️replica/⌨️command/🟦️.ts`,`
 import {existsSync,writeFileSync,readFileSync} from "node:fs";
 import {join} from "node:path";
 import {createReplicaProgressWatchV1} from ${JSON.stringify(progress)};
 export async function runReplicaCommandV1(_args,context){
  const first=join(context.root,"started"),record=join(context.root,"progress-intent");
  context.write(JSON.stringify({version:1,event:"started"}));
  if(existsSync(first)){
   writeFileSync(join(context.root,"next"),String(process.pid));
   await new Promise(done=>context.signal.addEventListener("abort",done,{once:true}));
   return {exitCode:0};
  }
  writeFileSync(first,String(process.pid));
  let advance=0;
  const monitor=createReplicaProgressWatchV1({
   pid:process.pid,now:()=>Date.now()+advance,signal:context.signal,
   probe:async()=>({store:true,local:true}),
   prepare:async value=>{
    const beat=JSON.parse(readFileSync(join(context.root,".cache/f/boot/beat.json"),"utf8"));
    if(beat.pid!==process.pid||beat.phase!=="run"||beat.lagMs>=1000)throw Error("Live owned child heartbeat required");
    writeFileSync(record,JSON.stringify(value));return true;
   },
   restart:()=>{
    const arm=globalThis[Symbol.for("semio.fleet.gitProgressRestart")];
    if(typeof arm!=="function"||arm()!==true)throw Error("Actual boot child force bound required");
   },
  });
  monitor.attested();
  setTimeout(()=>{advance=120001;},100);
  await monitor.run("git-heal-metadata",()=>new Promise(()=>{}));
  return {exitCode:0};
 }
 `);
 const shim=startShim(box,{SEMIO_FLEET_ENTRY_EARLY_MS:"300",SEMIO_FLEET_BOOT_GRACE_MS:"400",SEMIO_FLEET_BOOT_BEAT_MS:"100"});
 try{
  await until(()=>existsSync(join(box.repo,"next"))||shim.proc.exitCode!==null,9000);
  expect(shim.proc.exitCode).toBeNull();
  const first=Number(readFileSync(join(box.repo,"started"),"utf8")),next=Number(readFileSync(join(box.repo,"next"),"utf8"));
  expect(next).not.toBe(first);
  const intent=JSON.parse(readFileSync(join(box.repo,"progress-intent"),"utf8"));
  expect(intent).toMatchObject({pid:first,scope:"git-heal-metadata",reason:"git-metadata-progress-stall"});
  expect(intent.at-intent.began).toBeGreaterThanOrEqual(120000);
  expect(intent.at-intent.attested).toBeGreaterThanOrEqual(120000);
  expect(readEntryStateV1(box.entry)?.attempts.some(item=>item.outcome==="exit 1")).toBe(true);
  expect(existsSync(join(box.repo,".cache/f/boot/loop-blocked-restart.json"))).toBe(false);
 }finally{if(shim.proc.exitCode===null)await stopShim(shim);}
},20000);

test("a worktree supervisor with a broken static import falls back to the newest sealed snapshot, which runs with its reason shown in both languages",async()=>{
 const box=sandbox("static",{supervisor:failingSupervisor});
 const digest=writeSnapshot(join(box.repo,".cache","f","code"),"sealed-1",workingSupervisor);
 const shim=startShim(box);
 await until(()=>ranOf(box).startsWith("snapshot")&&phaseOf(box)==="running");
 const state=readEntryStateV1(box.entry)!;
 expect(state.source).toBe("snapshot");expect(state.digest).toBe(digest);
 expect(state.attempts.map(item=>item.source)).toEqual(["worktree"]);expect(state.attempts[0]!.outcome).toStartWith("early");
 expect(shim.out()).toContain("startet nicht");
 await stopShim(shim);
});

test("a machine that chose the native engine runs `repo replica run --handover` for the worktree and falls back to the script daemon when it does not start, and without the choice runs the script daemon",async()=>{
 const native=(label:string,body:string,choose:boolean)=>{
  const box=sandbox(label),bin=join(box.base,"bin");
  mkdirSync(bin,{recursive:true});
  const fake=join(bin,"repo");
  writeFileSync(fake,body);chmodSync(fake,0o755);
  if(choose)writeFileSync(join(box.entry,"engine"),"rust\n");
  return {box,fake};
 };
 const good=`#!/bin/sh\nmkdir -p "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot"\nprintf '%s' "$*" > "$SEMIO_FLEET_BOOT_ROOT/native.txt"\nprintf '{"pid":%s,"waiting":false}' "$$" > "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot/ready.json"\ntrap 'exit 0' TERM INT\nwhile :; do sleep 0.1; done\n`;
 const chosen=native("native-chosen",good,true);
 const shim=startShim(chosen.box,{SEMIO_FLEET_REPO:chosen.fake});
 await until(()=>existsSync(join(chosen.box.repo,"native.txt"))&&phaseOf(chosen.box)==="running");
 expect(readFileSync(join(chosen.box.repo,"native.txt"),"utf8")).toBe(`replica run --handover --worktree ${chosen.box.repo}`);
 expect(ranOf(chosen.box)).toBe("");
 expect<unknown>([0,143]).toContain(await stopShim(shim));
 const broken=native("native-broken","#!/bin/sh\nexit 3\n",true);
 const second=startShim(broken.box,{SEMIO_FLEET_REPO:broken.fake});
 await until(()=>ranOf(broken.box).startsWith("worktree")&&phaseOf(broken.box)==="running");
 expect<unknown>([0,143]).toContain(await stopShim(second));
 const unchosen=native("native-unchosen",good,false);
 const third=startShim(unchosen.box,{SEMIO_FLEET_REPO:unchosen.fake});
 await until(()=>ranOf(unchosen.box).startsWith("worktree")&&phaseOf(unchosen.box)==="running");
 expect(existsSync(join(unchosen.box.repo,"native.txt"))).toBe(false);
 expect<unknown>([0,143]).toContain(await stopShim(third));
});

const nativeTarget=():string=>`${{darwin:"darwin",win32:"win32"}[process.platform as string]??"linux"}-${{arm64:"aarch64",x64:"x86_64",ia32:"x86"}[process.arch as string]??process.arch}`;
const selfChecking=(ok:boolean,counter:string):string=>`#!/bin/sh\necho x >> "${counter}"\nif [ "$1 $2" = "replica self-check" ]; then echo '{"ok":${ok}${ok?"":',"error":"broken"'}}'; ${ok?"exit 0":"exit 1"}; fi\n`;

test("the health gate lets the native daemon run only for a binary whose self-check passed, once per binary, and fetches a missing binary from the sealed offer of the store",async()=>{
 const box=sandbox("gate",{store:true}),limits={...limitsV1({}),gateMs:20_000,gateRetryMs:600_000},environment=cleanEnvironment(),counter=join(box.base,"calls.txt"),file=join(box.entry,"native","repo");
 const calls=():number=>existsSync(counter)?readFileSync(counter,"utf8").trim().split("\n").length:0;
 expect(await gateNativeV1(box.entry,box.store,environment,limits)).toBe(false);
 expect(nativeEngineV1(box.entry,box.repo,environment)).toBeUndefined();
 const offered=selfChecking(true,counter),digest=sha("native-code"),name=`bin/repo-${nativeTarget()}${process.platform==="win32"?".exe":""}`;
 put(join(box.store,"v1","bootstrap","code",digest),`files/${name}`,offered);
 writeFileSync(join(box.store,"v1","bootstrap","code",digest,"sealed.json"),JSON.stringify({version:1,digest,createdMs:Date.now(),moduleRoot:relative,files:[{path:name,bytes:Buffer.byteLength(offered),sha256:sha(offered)}]}));
 rmSync(join(box.entry,"native","gate.json"),{force:true});
 expect(await gateNativeV1(box.entry,box.store,environment,limits)).toBe(true);
 expect(readFileSync(join(box.entry,"native","repo.digest"),"utf8")).toBe(digest);
 expect(nativeEngineV1(box.entry,box.repo,environment)?.args).toEqual(["replica","run","--handover","--worktree",box.repo]);
 const first=calls();expect(first).toBe(1);
 expect(await gateNativeV1(box.entry,box.store,environment,limits)).toBe(true);
 expect(calls()).toBe(first);
 writeFileSync(file,selfChecking(false,counter));chmodSync(file,0o755);
 expect(nativeEngineV1(box.entry,box.repo,environment)).toBeUndefined();
 expect(await gateNativeV1(box.entry,box.store,environment,limits)).toBe(false);
 expect(JSON.parse(readFileSync(join(box.entry,"native","gate.json"),"utf8")).reason).toContain("broken");
 const after=calls();
 expect(await gateNativeV1(box.entry,box.store,environment,limits)).toBe(false);
 expect(calls()).toBe(after);
 writeFileSync(join(box.entry,"engine"),"script\n");
 writeFileSync(file,offered);
 expect(await gateNativeV1(box.entry,box.store,environment,limits)).toBe(true);
 expect(nativeEngineV1(box.entry,box.repo,environment)).toBeUndefined();
});

test("an installed binary is staged as a fresh file after its self-check, the installed daemon binary stays when the check fails and an identical binary changes nothing",async()=>{
 const box=sandbox("stage",{store:true}),limits={...limitsV1({}),gateMs:20_000},environment=cleanEnvironment(),counter=join(box.base,"calls.txt"),file=join(box.entry,"native","repo"),lines:string[]=[];
 const staged=join(box.base,"installed-repo"),body=selfChecking(true,counter),broken=join(box.base,"broken-repo");
 writeFileSync(staged,body);writeFileSync(broken,selfChecking(false,counter));
 const first=await stageNativeV1(box.entry,staged,environment,limits,line=>lines.push(line));
 expect(first).toEqual({action:"staged",digest:sha(body),sourceDigest:null});
 expect(readFileSync(file,"utf8")).toBe(body);
 expect(statSync(file).mode&0o111).not.toBe(0);
 expect(readFileSync(join(box.entry,"native","repo.digest"),"utf8")).toBe(sha(body));
 expect(JSON.parse(readFileSync(join(box.entry,"native","gate.json"),"utf8"))).toMatchObject({ok:true,sha256:sha(body)});
 expect(nativeEngineV1(box.entry,box.repo,environment)?.args).toEqual(["replica","run","--handover","--worktree",box.repo]);
 expect(readdirSync(join(box.entry,"native")).filter(name=>name.startsWith(".repo."))).toEqual([]);
 const inode=statSync(file).ino;
 expect(await stageNativeV1(box.entry,staged,environment,limits)).toEqual({action:"current",digest:sha(body),sourceDigest:null});
 expect(statSync(file).ino).toBe(inode);
 const refused=await stageNativeV1(box.entry,broken,environment,limits,line=>lines.push(line));
 expect(refused.action).toBe("refused");
 expect(refused.reason).toContain("broken");
 expect(readFileSync(file,"utf8")).toBe(body);
 expect(readFileSync(join(box.entry,"native","repo.digest"),"utf8")).toBe(sha(body));
 expect(readdirSync(join(box.entry,"native")).filter(name=>name.startsWith(".repo."))).toEqual([]);
 expect(lines.join("\n")).toContain("failed its self-check");
 expect((await stageNativeV1(box.entry,join(box.base,"absent"),environment,limits)).action).toBe("refused");
 const next=selfChecking(true,counter)+"# newer\n";
 writeFileSync(staged,next);
 expect((await stageNativeV1(box.entry,staged,environment,limits)).action).toBe("staged");
 expect(readFileSync(join(box.entry,"native","repo.digest"),"utf8")).toBe(sha(next));
 expect(statSync(file).ino).not.toBe(inode);
});

const reporting=(digest:string|null,counter:string,body="#"):string=>`#!/bin/sh\necho x >> "${counter}"\nif [ "$1 $2" = "replica self-check" ]; then echo '{"ok":true,"digest":${digest===null?"null":`"${digest}"`}}'; exit 0; fi\n${body}\n`;

test("the publication policy of the boot program is the one of the native schema and its upgrade rule gives the verdict of every row of the shared fixture",()=>{
 expect(nativePublicationV1).toEqual(nativeSchema.definitions.Publication.const);
 for(const row of nativeFixture.upgrade){
  const records=row.records.map(record=>({version:1 as const,bytes:1,generation:null,publisher:"g1-m01",...record}));
  expect(nativeUpgradeV1({records,installed:row.installed,target:row.target,nowMs:row.nowMs}),row.name).toEqual({action:row.expect.action as "none"|"current"|"stage",sha256:row.expect.sha256});
 }
});

test("a published native binary is listed once, only the newest records stay, and a malformed record is skipped",()=>{
 const box=sandbox("publish",{store:true}),source=join(box.base,"binary"),target="darwin-aarch64",options=(nowMs:number)=>({target,sourceDigest:"a".repeat(64),publisher:"g1-m01",nowMs});
 writeFileSync(source,"one");
 expect(publishNativeV1(box.store,source,options(1000))).toBe(true);
 expect(publishNativeV1(box.store,source,options(2000))).toBe(false);
 expect(nativeRecordsV1(box.store,target).map(row=>[row.publishedAtMs,row.sha256,row.bytes,row.sourceDigest])).toEqual([[1000,sha("one"),3,"a".repeat(64)]]);
 expect(nativeRecordsV1(box.store,"win32-x86_64")).toEqual([]);
 for(const [index,body] of ["two","three","four","five","six"].entries()){writeFileSync(source,body);publishNativeV1(box.store,source,{...options(3000+index),sourceDigest:String(index+1).repeat(64)});}
 expect(nativeRecordsV1(box.store,target).map(row=>row.publishedAtMs)).toEqual([3004,3003,3002,3001]);
 const broken=join(box.store,"v1","native",target,"000000000000009-ffffffffffffffff");mkdirSync(broken,{recursive:true});writeFileSync(join(broken,"native.json"),"{\"version\":1}");
 expect(nativeRecordsV1(box.store,target)).toHaveLength(4);
 expect(readdirSync(join(box.store,"v1","native",target)).filter(name=>name.startsWith("."))).toEqual([]);
});

test("the install refreshes the installed gate copy only after the new copy answers a local status and refuses the shell verb, and never touches keys or roster",()=>{
 const meshReal=join(sourceDirectory,"..","🧷️sidecars","🕸️mesh"),tree=temp("gate-tree"),from=join(tree,"🥾️entry"),mesh=temp("gate-mesh"),environment=cleanEnvironment({SEMIO_FLEET_MESH_DIR:mesh,SEMIO_FLEET_ENTRY_DIR:temp("gate-entry")});
 const copy=(shell?:boolean,program?:string)=>{
  const target=join(tree,"🧷️sidecars","🕸️mesh");mkdirSync(join(target,"🧬️schema"),{recursive:true});mkdirSync(from,{recursive:true});
  const schema=JSON.parse(readFileSync(join(meshReal,"🧬️schema","🔣️.json"),"utf8"));if(shell===true)schema.definitions.Policy.const.verbs.shell.enabled=true;
  writeFileSync(join(target,"🧬️schema","🔣️.json"),JSON.stringify(schema,null,1));writeFileSync(join(target,"🟨️.mjs"),program??readFileSync(join(meshReal,"🟨️.mjs"),"utf8"));
 };
 expect(refreshGateV1({from,environment})).toEqual({action:"no-source"});
 copy();
 expect(refreshGateV1({from,environment})).toEqual({action:"absent"});
 const old={"mesh.mjs":"// old gate\n","mesh-schema.json":"{}\n","authorized_keys":"keys\n","known_hosts":"known\n","origin.json":"{}\n","fleet_user_ed25519":"secret\n"};
 for(const [name,body] of Object.entries(old))writeFileSync(join(mesh,name),body);
 copy(true);
 expect(refreshGateV1({from,environment}).action,"a schema that enables shell is refused").toBe("refused");
 copy(false,"export const =;\n");
 expect(refreshGateV1({from,environment}).action,"a program that does not parse is refused").toBe("refused");
 for(const [name,body] of Object.entries(old))expect(readFileSync(join(mesh,name),"utf8"),`${name} stays after a refusal`).toBe(body);
 copy();
 expect(refreshGateV1({from,environment})).toEqual({action:"refreshed"});
 for(const name of ["authorized_keys","known_hosts","origin.json","fleet_user_ed25519"])expect(readFileSync(join(mesh,name),"utf8")).toBe(old[name as keyof typeof old]);
 const program=readFileSync(join(mesh,"mesh.mjs"),"utf8");
 expect(program).toContain('import meshSchemaDocument from "./mesh-schema.json"');
 expect(JSON.parse(readFileSync(join(mesh,"mesh-schema.json"),"utf8")).definitions.Policy.const.verbs.shell.enabled).toBe(false);
 expect(readdirSync(mesh).filter(name=>name.startsWith(".refresh-"))).toEqual([]);
 const ask=(command:string)=>Bun.spawnSync([process.execPath,join(mesh,"mesh.mjs"),"gate","local"],{env:{...environment,SSH_ORIGINAL_COMMAND:command},stdout:"pipe",stderr:"pipe"});
 expect(JSON.parse(ask("status").stdout.toString()).ok).toBe(true);
 expect(ask("shell id").exitCode).toBe(77);
 expect(refreshGateV1({from,environment})).toEqual({action:"current"});
});

test("a store that does not answer never blocks the boot: the record of the native binary and the event pins are read asynchronously and each read ends after the store limit",async()=>{
 if(process.platform==="win32")return;
 const box=sandbox("blocked-store",{store:true}),target=nativeTarget(),limits={...limitsV1({}),storeMs:300,gateMs:20_000},environment=cleanEnvironment(),fifos:string[]=[];
 const fifo=(path:string)=>{mkdirSync(dirname(path),{recursive:true});expect(spawnSync("mkfifo",[path]).status).toBe(0);fifos.push(path);};
 fifo(join(box.store,"v1","native",target,"000000000000001-aaaaaaaaaaaaaaaa","native.json"));
 fifo(join(box.store,"v1","bootstrap","event-pins.json"));
 let beats=0;const beat=setInterval(()=>{beats++;},50);
 try{
  const started=Date.now();
  expect(await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits)).toEqual({action:"none",digest:null});
  expect(await bootChannelV1({entry:box.entry,store:box.store,worktree:box.repo,moduleRel:relative,environment,limits,say:()=>{}})).not.toBe("installed");
  expect(Date.now()-started,"the blocked store costs its limits and not more").toBeLessThan(5_000);
  expect(beats,"the event loop kept running while the store was blocked").toBeGreaterThan(5);
 }finally{clearInterval(beat);for(const path of fifos)spawnSync("sh",["-c",`: > "${path}"`],{timeout:2000});}
});

test("a source digest that names one binary of a target names no other of it and a sealed entry is never overwritten with other content",()=>{
 const box=sandbox("one-digest",{store:true}),source=join(box.base,"binary"),target=nativeTarget(),digest="c".repeat(64),entry=join(box.store,"v1","bootstrap","code",digest),options=(nowMs:number,publisher:string)=>({target,sourceDigest:digest,publisher,nowMs});
 writeFileSync(source,"first build");
 expect(publishNativeV1(box.store,source,options(1000,"g1-server"))).toBe(true);
 writeFileSync(source,"second build");
 expect(()=>publishNativeV1(box.store,source,options(2000,"g1-server"))).toThrow("already names");
 expect(()=>publishNativeV1(box.store,source,options(3000,"g1-m02"))).toThrow("already names");
 expect(nativeRecordsV1(box.store,target)).toHaveLength(1);
 const seal=readFileSync(join(entry,"sealed.json"),"utf8");
 expect(()=>publishBootstrapV1(box.store,{...nativeRecordsV1(box.store,target)[0]!,sha256:sha("second build")})).toThrow("never overwritten");
 expect(readFileSync(join(entry,"sealed.json"),"utf8")).toBe(seal);
 writeFileSync(source,"first build");
 expect(publishNativeV1(box.store,source,options(4000,"g1-server"))).toBe(false);
});

test("the publication writes the entry that shipped updaters read: a sealed snapshot named by the source digest, linked to the payload, healed when damaged and kept for a record that names it",async()=>{
 const box=sandbox("bootstrap",{store:true}),source=join(box.base,"binary"),target=nativeTarget(),name=`bin/repo-${target}${target.startsWith("win32")?".exe":""}`,digest="a".repeat(64),entry=join(box.store,"v1","bootstrap","code",digest),policy=nativeSchema.definitions.Publication.const.bootstrap;
 for(const row of nativeFixture.bootstrap){
  const windows=row.target.startsWith("win32"),name=`bin/repo-${row.target}${windows?".exe":""}`;
  expect(row.sourceDigest===null?null:[...policy.directory,row.sourceDigest].join("/"),row.name).toBe(row.entry);
  expect(row.sourceDigest===null?null:`${policy.files}/${name}`,row.name).toBe(row.binary);
  expect(row.sourceDigest===null?[]:[name],row.name).toEqual(row.files);
 }
 writeFileSync(source,"native binary");
 expect(publishNativeV1(box.store,source,{target,sourceDigest:digest,publisher:"g1-m01",nowMs:1000})).toBe(true);
 const seal=JSON.parse(readFileSync(join(entry,policy.seal),"utf8")) as {digest:string;files:{path:string;bytes:number;sha256:string;executable:boolean}[]};
 expect(seal.digest).toBe(digest);
 expect(seal.files).toEqual([{path:name,bytes:13,sha256:sha("native binary"),executable:process.platform!=="win32"}]);
 const file=join(entry,"files",...name.split("/"));
 expect(readFileSync(file,"utf8")).toBe("native binary");
 const {listStoreCodeV1,verifyCodeSnapshotV1}=await import("../../../🛡️resilience/🟦️.ts");
 expect((await listStoreCodeV1(box.store)).map(item=>item.digest)).toEqual([digest]);
 expect(await verifyCodeSnapshotV1(entry)).toBeNull();
 expect(readdirSync(join(box.store,"v1","bootstrap","code")).filter(name=>name.startsWith("."))).toEqual([]);
 expect(nativeSourceDigestsV1(box.store)).toEqual([digest]);
 expect(nativeSourceDigestsV1(box.store,"win32-x86_64")).toEqual([]);
 expect(publishNativeV1(box.store,source,{target,sourceDigest:digest,publisher:"g1-m01",nowMs:2000})).toBe(false);
 rmSync(file);writeFileSync(file,"tampered");
 expect(publishNativeV1(box.store,source,{target,sourceDigest:digest,publisher:"g1-m01",nowMs:3000}),"an existing record heals its damaged entry").toBe(false);
 expect(readFileSync(file,"utf8")).toBe("native binary");
 rmSync(entry,{recursive:true,force:true});
 expect(publishBootstrapV1(box.store,nativeRecordsV1(box.store,target)[0]!)).toBe(true);
 expect(publishBootstrapV1(box.store,nativeRecordsV1(box.store,target)[0]!)).toBe(false);
 writeFileSync(source,"without sources");
 publishNativeV1(box.store,source,{target:nativeTarget()==="linux-x86_64"?"darwin-aarch64":"linux-x86_64",publisher:"g1-m01",nowMs:4000});
 expect(readdirSync(join(box.store,"v1","bootstrap","code"))).toEqual([digest]);
});

test("a worker stages the newest published native binary of its platform behind its record: payload digest, self-check and source digest; a tampered or foreign binary never replaces the installed one",async()=>{
 const box=sandbox("upgrade",{store:true}),limits={...limitsV1({}),gateMs:20_000},environment=cleanEnvironment(),counter=join(box.base,"calls.txt"),file=join(box.entry,"native","repo"),target=nativeTarget(),lines:string[]=[],source=join(box.base,"binary");
 const sources="b".repeat(64),body=reporting(sources,counter,"# published"),old=reporting(null,counter,"# old");
 writeFileSync(source,old);
 expect((await stageNativeV1(box.entry,source,environment,limits)).action).toBe("staged");
 const installedAt=Math.floor(statSync(file).mtimeMs);
 expect(await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+1)).toEqual({action:"none",digest:null});
 writeFileSync(source,body);
 publishNativeV1(box.store,source,{sourceDigest:sources,publisher:"g1-m01",nowMs:installedAt-10_000});
 expect((await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+1)).action,"a publication older than the installed file is current").toBe("current");
 rmSync(join(box.store,"v1","native"),{recursive:true,force:true});
 expect(publishNativeV1(box.store,source,{sourceDigest:sources,publisher:"g1-m01",nowMs:installedAt+10_000})).toBe(true);
 const inode=statSync(file).ino,staged=await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,line=>lines.push(line),installedAt+20_000);
 expect(staged).toEqual({action:"staged",digest:sha(body),sourceDigest:sources});
 expect(readFileSync(file,"utf8")).toBe(body);expect(statSync(file).ino).not.toBe(inode);
 expect(readFileSync(join(box.entry,"native","repo.digest"),"utf8")).toBe(sources);
 expect((await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+30_000)).action).toBe("current");
 const foreign=reporting("c".repeat(64),counter,"# foreign");writeFileSync(source,foreign);
 publishNativeV1(box.store,source,{sourceDigest:"d".repeat(64),publisher:"g1-m02",nowMs:installedAt+40_000});
 const refused=await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,line=>lines.push(line),installedAt+50_000);
 expect(refused.action).toBe("refused");expect(refused.reason).toContain("of its record");
 expect(readFileSync(file,"utf8")).toBe(body);
 const record=nativeRecordsV1(box.store,target)[0]!;
 writeFileSync(join(record.directory,process.platform==="win32"?"repo.exe":"repo"),"tampered");
 const tampered=await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,installedAt+60_000);
 expect(tampered.action).toBe("refused");expect(tampered.reason).toContain("does not match its record");
 expect(readFileSync(file,"utf8")).toBe(body);
 expect(readdirSync(join(box.entry,"native")).filter(name=>name.startsWith(".repo."))).toEqual([]);
});

test("without an engine file a machine runs the script daemon until the health gate passes, then hands over to the native daemon by itself, and a native daemon that does not start is gated off",async()=>{
 const daemon=(counter:string)=>`#!/bin/sh\necho x >> "${counter}"\nif [ "$1 $2" = "replica self-check" ]; then echo '{"ok":true}'; exit 0; fi\nmkdir -p "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot"\nprintf '%s' "$*" > "$SEMIO_FLEET_BOOT_ROOT/native.txt"\nprintf '{"pid":%s,"waiting":false}' "$$" > "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot/ready.json"\ntrap 'exit 0' TERM INT\nwhile :; do sleep 0.1; done\n`;
 const box=sandbox("auto",{store:true}),counter=join(box.base,"calls.txt"),name=`bin/repo-${nativeTarget()}${process.platform==="win32"?".exe":""}`,body=daemon(counter),digest=sha("auto-native");
 const shim=startShim(box,{SEMIO_FLEET_ENTRY_EARLY_MS:"200",SEMIO_FLEET_ENTRY_BACKOFF_MS:"100",SEMIO_FLEET_ENTRY_GATE_RETRY_MS:"300"});
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running");
 expect(existsSync(join(box.repo,"native.txt"))).toBe(false);
 put(join(box.store,"v1","bootstrap","code",digest),`files/${name}`,body);
 writeFileSync(join(box.store,"v1","bootstrap","code",digest,"sealed.json"),JSON.stringify({version:1,digest,createdMs:Date.now(),moduleRoot:relative,files:[{path:name,bytes:Buffer.byteLength(body),sha256:sha(body)}]}));
 await until(()=>existsSync(join(box.repo,"native.txt"))&&phaseOf(box)==="running",60_000);
 expect(readFileSync(join(box.repo,"native.txt"),"utf8")).toBe(`replica run --handover --worktree ${box.repo}`);
 expect(readFileSync(join(box.entry,"native","repo.digest"),"utf8")).toBe(digest);
 expect<unknown>([0,143]).toContain(await stopShim(shim));
});

test("a boot program whose shim was killed stops by itself and takes its daemon down with it",async()=>{
 const box=sandbox("orphan");
 const shim=startShim(box);
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running");
 const pid=readEntryStateV1(box.entry)!.pid,alive=(id:number):boolean=>{try{process.kill(id,0);return true;}catch{return false;}};
 const child=JSON.parse(readFileSync(join(box.repo,".cache","f","boot","ready.json"),"utf8")) as {pid:number};
 expect(alive(pid)).toBe(true);expect(alive(child.pid)).toBe(true);
 shim.proc.kill("SIGKILL");
 await until(()=>!alive(pid),20_000);
 await until(()=>!alive(child.pid),20_000);
});

const blockedSupervisor=`import {mkdirSync,writeFileSync} from "node:fs";\nimport {join} from "node:path";\nconst root=process.env.SEMIO_FLEET_BOOT_ROOT,boot=join(root,".cache","f","boot");\nmkdirSync(boot,{recursive:true});\nwriteFileSync(join(root,"ran.txt"),process.env.SEMIO_FLEET_BOOT_SOURCE+" "+(process.env.SEMIO_FLEET_BOOT_BASE??""));\nwriteFileSync(join(boot,"ready.json"),JSON.stringify({pid:process.pid,waiting:false}));\nconst beat=()=>writeFileSync(join(boot,"beat.json"),JSON.stringify({version:1,pid:process.pid,parent:process.ppid,startedMs:Date.now(),wallMs:Date.now(),phase:"run",base:root,source:"worktree",lagMs:Number(process.env.FAKE_LAG??"0"),activity:"walk"}));\nbeat();setInterval(beat,100);\n`;

test("the installed boot program ends a daemon whose beat says its loop is blocked for the kill limit, leaves a loop-blocked-restart record with the declared activity, shows the end in its state and starts again",async()=>{
 const box=sandbox("blocked-entry",{supervisor:blockedSupervisor});
 const shim=startShim(box,{SEMIO_FLEET_ENTRY_KILL_MS:"3000",SEMIO_FLEET_ENTRY_EARLY_MS:"200",FAKE_LAG:"5000"});
 const recordFile=join(box.repo,".cache","f","boot","loop-blocked-restart.json");
 await until(()=>existsSync(recordFile),60_000);
 const record=JSON.parse(readFileSync(recordFile,"utf8")) as {count:number;phase:string;reason:string;activity:string;lagMs:number};
 expect(record.count).toBeGreaterThanOrEqual(1);expect(record.phase).toBe("run");expect(record.reason).toBe("blocked");expect(record.activity).toBe("walk");expect(record.lagMs).toBe(5000);
 await until(()=>shim.out().includes("Der Daemon wurde beendet")&&shim.out().includes("event loop was blocked for 5 s in walk"),30_000);
 await stopShim(shim);
});

test("watchdog silence retains its owned running beat across missing and foreign samples",async()=>{
 const rows=JSON.parse(readFileSync(join(import.meta.dirname,"🧫️fixtures","🔣️.json"),"utf8")).watchdogSilence as {name:string;pidOffset:number|null}[];
 const silentMs=750,db=new Database(":memory:");
 try{for(const row of rows){
  const supervisor=blockedSupervisor.replace('beat();setInterval(beat,100);','beat();setInterval(()=>{},100);'),box=sandbox(row.name,{supervisor});
  const shim=startShim(box,{SEMIO_FLEET_ENTRY_SILENT_MS:String(silentMs),SEMIO_FLEET_ENTRY_EARLY_MS:"100"});
  try{
   await until(()=>phaseOf(box)==="running");
   const directory=join(box.repo,".cache","f","boot"),beatFile=join(directory,"beat.json"),recordFile=join(directory,"loop-blocked-restart.json");
   const first=JSON.parse(readFileSync(beatFile,"utf8"));
   const replacement=row.pidOffset===null?null:{...first,pid:first.pid+row.pidOffset,wallMs:Date.now(),activity:"foreign"};
   if(replacement===null)rmSync(beatFile);else writeFileSync(beatFile,JSON.stringify(replacement));
   await until(()=>existsSync(recordFile),4200);
   const record=JSON.parse(readFileSync(recordFile,"utf8"));
   const expected=db.query<{activity:string;reason:string},[number,number,string,number,string|null,number|null,number,number]>(
    "with samples(pid,activity,seen) as (values (?1,?3,?4),( ?2,?5,?6 )) select activity,'silent' as reason from samples where pid=?1 and ?7-seen>?8 order by seen desc limit 1"
   ).get(first.pid,replacement?.pid??-1,first.activity,first.wallMs,replacement?.activity??null,replacement?.wallMs??null,record.wallMs,silentMs);
   expect(record).toMatchObject({pid:first.pid,phase:"run",...expected});
   expect(expected?.reason).toBe("silent");
  }finally{await stopShim(shim);}
 }}finally{db.close();}
},22000);

test("the boot path needs no image mount: a hanging image attach never delays the daemon, which starts first and independently",async()=>{
 const box=sandbox("image-hang");
 put(box.repo,`${relative}/🖼️fixed-images/🟨️.mjs`,`import {spawnSync} from "node:child_process";import {writeFileSync} from "node:fs";\nexport function attachFixedImagesV1(worktree){writeFileSync(worktree+"/attach-started.txt","1");spawnSync("sleep",["25"]);}\nexport const fixedImagesNoticesV1=()=>[];\n`);
 const shim=startShim(box);
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running",8000);
 await until(()=>existsSync(join(box.repo,"attach-started.txt")),8000);
 expect(shim.proc.exitCode).toBeNull();
 await stopShim(shim);
});

test("the service shim bounds the image opener and notes every start, so a hung disk arbitration never keeps the boot program from starting",async()=>{
 if(process.platform!=="darwin")return;
 const box=sandbox("shim-attach");
 mkdirSync(join(box.repo,".cache","b","x","m"),{recursive:true});writeFileSync(join(box.repo,".cache","b","x","fixed.dmg"),"x");
 put(box.repo,`${relative}/🖼️fixed-images/🟨️.mjs`,`import {spawnSync} from "node:child_process";import {writeFileSync} from "node:fs";\nwriteFileSync(process.argv[2]+"/opener-started.txt","1");spawnSync("sleep",["40"]);\n`);
 const started=Date.now(),shim=startShim(box,{SEMIO_BOOT_ATTACH_SECONDS:"2"});
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running",20_000);
 expect(existsSync(join(box.repo,"opener-started.txt"))).toBe(true);
 expect(Date.now()-started).toBeLessThan(30_000);
 expect(shim.out()).toContain("did not finish within 2 s");
 expect(shim.out()).toMatch(/starting .*boot\.mjs/u);
 expect(readFileSync(join(box.entry,"shim.txt"),"utf8")).toMatch(/starting .*boot\.mjs/u);
 await stopShim(shim);
},40_000);

test("below the disk floor of the sealed gate the boot program starts the gate collect in the background, once, and never with enough space or without a gate",async()=>{
 const entry=temp("disk"),mark=join(entry,"collected.txt");
 const seal=(floorBytes:number)=>{put(entry,"gate/🧬️schema/🔣️.json",JSON.stringify({definitions:{Policy:{const:{disk:{floorBytes}}}}}));};
 const environment={...process.env,MARK:mark},state={child:null as unknown as {exitCode:number|null;signalCode:string|null},atMs:0},lines:string[]=[];
 expect(diskPressureV1(entry,environment,()=>5)).toBeUndefined();
 expect(freeDiskInBackgroundV1({entry,environment,state,say:line=>lines.push(line),free:()=>5})).toEqual({action:"skipped"});
 seal(100);put(entry,"gate/🟨️.mjs",'import {writeFileSync} from "node:fs";writeFileSync(process.env.MARK,process.argv[2]);\n');
 expect(diskPressureV1(entry,environment,()=>5)).toEqual({floorBytes:100,freeBytes:5,below:true});
 expect(freeDiskInBackgroundV1({entry,environment,state,say:line=>lines.push(line),free:()=>500})).toEqual({action:"skipped"});
 expect(existsSync(mark)).toBe(false);
 expect(freeDiskInBackgroundV1({entry,environment,state,now:1_000_000,say:line=>lines.push(line),free:()=>5})).toEqual({action:"started"});
 await until(()=>existsSync(mark),10_000);expect(readFileSync(mark,"utf8")).toBe("collect");
 expect(lines.length).toBe(1);expect(lines[0]).toContain(" / ");
 expect(freeDiskInBackgroundV1({entry,environment,state,now:1_000_100,say:()=>{},free:()=>5})).toEqual({action:"skipped"});
 await until(()=>state.child.exitCode!==null,10_000);
 expect(freeDiskInBackgroundV1({entry,environment,state,now:1_000_200,say:()=>{},free:()=>5})).toEqual({action:"skipped"});
 rmSync(mark);
 expect(freeDiskInBackgroundV1({entry,environment,state,now:1_000_000+600_000,say:()=>{},free:()=>5})).toEqual({action:"started"});
 await until(()=>existsSync(mark),10_000);
});

test("a missing worktree is a visible waiting state that never exits, and the program starts the code when the worktree appears",async()=>{
 const box=sandbox("missing",{worktree:false});
 const shim=startShim(box);
 await until(()=>phaseOf(box)==="waiting");
 expect(readEntryStateV1(box.entry)!.reason).toContain("does not exist");
 await Bun.sleep(1200);
 expect(shim.proc.exitCode).toBeNull();expect(phaseOf(box)).toBe("waiting");
 put(box.repo,`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`,workingSupervisor);
 put(box.repo,".cache/f/machine.json",JSON.stringify({version:1,originId:"w1",groupId:"g1",storeRoot:box.store,key:"0".repeat(32)}));
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running");
 await stopShim(shim);
});

test("with the store unreachable and no local code the program keeps polling with a state file, and runs the snapshot of the store as soon as the store answers",async()=>{
 const box=sandbox("unreachable",{supervisor:failingSupervisor});
 const shim=startShim(box);
 await until(()=>phaseOf(box)==="exhausted");
 const state=readEntryStateV1(box.entry)!;
 expect(state.nextMs).toBeGreaterThan(Date.now()-1000);expect(state.reason.length).toBeGreaterThan(0);
 await Bun.sleep(1200);
 expect(shim.proc.exitCode).toBeNull();
 const wall=readEntryStateV1(box.entry)!.wallMs;
 await Bun.sleep(300);
 expect(existsSync(join(box.entry,"code"))).toBe(false);
 const digest=writeSnapshot(join(box.store,"v1","bootstrap","code"),"store-1",workingSupervisor);
 await until(()=>ranOf(box).startsWith("store")&&phaseOf(box)==="running");
 expect(readEntryStateV1(box.entry)!.digest).toBe(digest);expect(readEntryStateV1(box.entry)!.wallMs).toBeGreaterThanOrEqual(wall);
 expect(existsSync(join(box.entry,"code",digest,"sealed.json"))).toBe(true);
 await stopShim(shim);
});

test("a corrupt store snapshot (hash mismatch) is never run or installed, and a valid one next to it is used",async()=>{
 const box=sandbox("corrupt",{supervisor:failingSupervisor,store:true});
 const bad=writeSnapshot(join(box.store,"v1","bootstrap","code"),"corrupt",workingSupervisor,true);
 const shim=startShim(box);
 await until(()=>phaseOf(box)==="exhausted");
 await Bun.sleep(400);
 expect(ranOf(box)).toBe("");expect(existsSync(join(box.entry,"code",bad))).toBe(false);
 expect(shim.out()).toContain("hashes differ");
 const good=writeSnapshot(join(box.store,"v1","bootstrap","code"),"valid",workingSupervisor);
 await until(()=>ranOf(box).startsWith("store")&&phaseOf(box)==="running");
 expect(readEntryStateV1(box.entry)!.digest).toBe(good);expect(existsSync(join(box.entry,"code",bad))).toBe(false);
 await stopShim(shim);
});

test("a snapshot that fails early is refused for a while and not run again, while the worktree code is tried again every round",async()=>{
 const box=sandbox("refused",{supervisor:failingSupervisor,store:true});
 const bad=writeSnapshot(join(box.repo,".cache","f","code"),"bad",failingSupervisor);
 const shim=startShim(box);
 await until(()=>(readEntryStateV1(box.entry)?.attempts.filter(item=>item.source==="worktree").length??0)>=2);
 const attempts=readEntryStateV1(box.entry)!.attempts;
 expect(attempts.filter(item=>item.digest===bad)).toHaveLength(1);
 expect(JSON.parse(readFileSync(join(box.entry,"refused.json"),"utf8")).digests[bad]).toBeGreaterThan(Date.now());
 await stopShim(shim);
});

test("a worktree that does not start never runs a sealed snapshot older than the code the store pins: the pinned code runs instead, and without it the daemon stays stopped with the reason",async()=>{
 const old=Date.now()-3_600_000;
 const first=sandbox("floor-pinned",{supervisor:failingSupervisor,store:true});
 const ancient=writeSnapshot(join(first.repo,".cache","f","code"),"ancient",workingSupervisor,false,old);
 const pinned=writeSnapshot(join(first.store,"v1","bootstrap","code"),"pinned",workingSupervisor);
 writeFileSync(join(first.store,"v1","bootstrap","event-pins.json"),JSON.stringify({version:1,pins:{"1":pinned}}));
 const running=startShim(first);
 await until(()=>ranOf(first).length>0&&phaseOf(first)==="running");
 expect(ranOf(first).startsWith("store")).toBe(true);expect(readEntryStateV1(first.entry)!.digest).toBe(pinned);expect(readEntryStateV1(first.entry)!.digest).not.toBe(ancient);
 await stopShim(running);
 const second=sandbox("floor-stopped",{supervisor:failingSupervisor,store:true});
 writeSnapshot(join(second.repo,".cache","f","code"),"ancient",workingSupervisor,false,old);
 const newest=writeSnapshot(join(second.store,"v1","bootstrap","code"),"pinned-only-in-pin",workingSupervisor);
 rmSync(join(second.store,"v1","bootstrap","code",newest,"files"),{recursive:true,force:true});
 writeFileSync(join(second.store,"v1","bootstrap","event-pins.json"),JSON.stringify({version:1,pins:{"1":newest}}));
 const stopped=startShim(second);
 await until(()=>phaseOf(second)==="exhausted");
 await Bun.sleep(400);
 expect(ranOf(second)).toBe("");
 expect(readEntryStateV1(second.entry)!.reason).toContain("stays stopped");
 await stopShim(stopped);
});

test("the real module end to end: a worktree module that does not load is named in start-failure.json and in the fallback reason of the attestation, not only as exit 70",async()=>{
 const {repo,module}=moduleCopy("named"),store=temp("store"),entry=join(temp("entry"),"e");
 put(repo,"a.txt","alpha\n");
 const options:ReplicaOptionsV1={worktree:repo,storeRoot:store,originId:"w1",groupId:"g1",pollMilliseconds:20,scanSeconds:5,persistMilliseconds:0};
 await seedV1(options);
 const digest=await codeDigestV1(module);
 expect((await sealCodeV1({root:repo,moduleRoot:module,digest,digestOf:codeDigestV1})).created).toBe(true);
 expect((await maintainEntryV1({worktree:repo,moduleRoot:module,storeRoot:store,entryDirectory:entry})).action).toBe("installed");
 writeFileSync(join(module,"🔁️replica","📜️script.ts"),"export const x=;\n");
 const proc=Bun.spawn(["sh",join(entry,"boot.sh"),"run"],{cwd:repo,stdout:"pipe",stderr:"pipe",env:cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:entry,PATH:`${dirname(process.execPath)}:${process.env.PATH??""}`,SEMIO_FLEET_ENTRY_EARLY_MS:"20000",SEMIO_FLEET_ENTRY_BACKOFF_MS:"200"})});
 running.push(proc);
 await until(()=>{try{const attestation=JSON.parse(readFileSync(join(store,"v1","origins","w1","attest.json"),"utf8")) as {fallback?:{guard:string}};return attestation.fallback?.guard==="code-fallback";}catch{return false;}},120_000);
 const failure=JSON.parse(readFileSync(join(repo,".cache","f","boot","start-failure.json"),"utf8")) as {reason:string};
 expect(failure.reason).toContain("does not load");
 const attestation=JSON.parse(readFileSync(join(store,"v1","origins","w1","attest.json"),"utf8")) as {fallback:{reason:string}};
 expect(attestation.fallback.reason).toContain("exit 70");expect(attestation.fallback.reason).toContain("does not load");
 proc.kill("SIGTERM");
 expect(await Promise.race([proc.exited,Bun.sleep(30_000).then(()=>"hung")])).not.toBe("hung");
},180_000);

test("the trampoline hands run over to the installed program of its own worktree, and uses the supervisor for every other command, a foreign worktree, a damaged installation and a program that fails at once",async()=>{
 const base=temp("trampoline"),repo=join(base,"wt"),entry=join(base,"entry");
 const module=join(repo,...relative.split("/")),script=join(module,"🔁️replica","📜️script.ts");
 mkdirSync(dirname(script),{recursive:true});copyFileSync(trampoline,script);
 put(module,"🔁️replica/🛟️supervisor/🟦️.ts","export async function scriptMainV1(argv:readonly string[]):Promise<number>{process.stdout.write(`supervisor ${argv.join(\" \")}\\n`);return 0;}\n");
 const install=(shimText:string,worktree:string):void=>{
  mkdirSync(entry,{recursive:true});
  const files:Record<string,string>={"boot.mjs":"// boot\n","boot.sh":shimText,"boot.ps1":"# boot\n",[readerInstalled]:"// reader\n"};
  mkdirSync(join(entry,"💽️statfs"),{recursive:true});
  for(const [name,text] of Object.entries(files))writeFileSync(join(entry,name),text);
  chmodSync(join(entry,"boot.sh"),0o755);
  writeFileSync(join(entry,"entry.json"),JSON.stringify({version:1,bootVersion:1,files:Object.fromEntries(Object.entries(files).map(([name,text])=>[name,{sha256:sha(text),bytes:Buffer.byteLength(text)}])),worktree,module:relative,store:null,installedMs:1}));
 };
 const run=(...args:string[]):{out:string;code:number}=>{const done=Bun.spawnSync([process.execPath,script,...args],{cwd:base,env:cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:entry}),stdout:"pipe",stderr:"pipe"});return {out:done.stdout.toString(),code:done.exitCode??-1};};
 expect(run("run").out).toBe("supervisor run\n");
 install("#!/bin/sh\necho \"booted $@ $SEMIO_FLEET_ENTRY\"\nexit 0\n",repo);
 expect(run("run").out).toBe("booted run trampoline\n");
 expect(run("status").out).toBe("supervisor status\n");
 expect(run("--boot-child","run").out).toBe("supervisor --boot-child run\n");
 install("#!/bin/sh\necho \"booted $@\"\nexit 75\n",repo);
 expect(run("run")).toEqual({out:"booted run\n",code:75});
 install("#!/bin/sh\necho failing\nexit 3\n",repo);
 expect(run("run").out).toBe("failing\nsupervisor run\n");
 install("#!/bin/sh\necho \"booted\"\n",join(base,"other"));
 expect(run("run").out).toBe("supervisor run\n");
 install("#!/bin/sh\necho \"booted\"\n",repo);
 writeFileSync(join(entry,"boot.sh"),"#!/bin/sh\necho tampered\n");
 expect(run("run").out).toBe("supervisor run\n");
});

test("the guard admits a trampoline that parses and passes its self-test and refuses every other file, and the real trampoline passes it",async()=>{
 for(const item of fixture.guards){
  const file=join(temp("guard"),"script.ts");
  writeFileSync(file,item.source);
  const why=await admitEntryScriptV1(file,{timeoutMs:20_000});
  expect(why===undefined,`${item.name}: ${why??"admitted"}`).toBe(item.admitted);
 }
 expect(await admitEntryScriptV1(trampoline)).toBeUndefined();
 expect(entryGuardedV1(entryScriptPathV1)).toBe(true);expect(entryGuardedV1(`${relative}/🔁️replica/🟦️.ts`)).toBe(false);
 expect(readFileSync(trampoline,"utf8").match(/\bfrom\s*"([^"]+)"/gu)!.every(item=>item.includes("\"node:"))).toBe(true);
 expect(readFileSync(trampoline,"utf8").length).toBeLessThan(16*1024);
});

test("a daemon refuses an incoming change of the trampoline that does not pass the guard, keeps the previous content, reports the guard, and applies a good change afterwards",async()=>{
 const store=temp("store"),a=temp("a"),b=temp("b");
 const good=readFileSync(trampoline,"utf8"),path=entryScriptPathV1;
 put(a,path,good);
 const optionsA:ReplicaOptionsV1={worktree:a,storeRoot:store,originId:"a1",groupId:"g1",pollMilliseconds:10,persistMilliseconds:0,watch:false,moduleHold:{enabled:false}},optionsB:ReplicaOptionsV1={worktree:b,storeRoot:store,originId:"b1",groupId:"g1",pollMilliseconds:10,persistMilliseconds:0,watch:false};
 await seedV1(optionsA);mkdirSync(b,{recursive:true});await joinV1(optionsB);
 expect(readFileSync(join(b,...path.split("/")),"utf8")).toBe(good);
 const ra=await openReplicaV1(optionsA),events:ReplicaEventV1[]=[],rb=await openReplicaV1(optionsB,event=>events.push(event));
 put(a,path,"import {x} from \"left-pad\";\nexport const broken=;\n");await publishOnceV1(ra);
 await followOnceV1(rb);await applyQueue(rb,undefined);
 expect(readFileSync(join(b,...path.split("/")),"utf8")).toBe(good);
 const refusal=events.find(event=>event.event==="refused"&&event.path===path);
 expect(refusal?.reason).toStartWith("entry-guard:");
 expect(rb.failures.summary().map(item=>item.kind)).toContain("entry-guard");
 put(a,path,`${good}// a harmless comment\n`);await publishOnceV1(ra);
 await followOnceV1(rb);await applyQueue(rb,undefined);
 expect(readFileSync(join(b,...path.split("/")),"utf8")).toBe(`${good}// a harmless comment\n`);
 await closeReplicaV1(ra);await closeReplicaV1(rb);
});

test("the LaunchAgent of a macOS account is pointed at the shim by its own daemon: only the exact rendered shape, linted, the previous file kept, and a second run changes nothing",()=>{
 const home=temp("home"),entry=join(home,"Library","Application Support","semio","fleet","entry"),file=join(home,"Library","LaunchAgents","tech.semio.fleet.replica.plist");
 const old=`<?xml version="1.0" encoding="UTF-8"?>\n<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">\n<plist version="1.0">\n<dict>\n<key>Label</key><string>tech.semio.fleet.replica</string>\n<key>LimitLoadToSessionType</key><string>Aqua</string>\n<key>WorkingDirectory</key><string>/Users/w/Documents/semio/r</string>\n<key>ProgramArguments</key><array><string>/usr/local/bin/repo</string><string>./📜️script.ts</string><string>run</string></array>\n<key>RunAtLoad</key><true/>\n<key>KeepAlive</key><true/>\n</dict>\n</plist>\n`;
 put(home,"Library/LaunchAgents/tech.semio.fleet.replica.plist",old);
 expect(migrateAgentV1({home,entryDirectory:entry,platform:"linux"})).toBe("absent");
 expect(migrateAgentV1({home,entryDirectory:entry,platform:"darwin",lint:process.platform==="darwin"})).toBe("rewritten");
 const next=readFileSync(file,"utf8");
 expect(next).toContain(`<array><string>/bin/sh</string><string>${join(entry,"boot.sh")}</string><string>run</string></array>`);
 expect(next).not.toContain("WorkingDirectory");expect(next).not.toContain("script.ts");expect(next).toContain("<key>KeepAlive</key><true/>");
 expect(readFileSync(join(entry,"agent.plist.previous"),"utf8")).toBe(old);
 if(process.platform==="darwin")expect(Bun.spawnSync(["plutil","-lint",file]).exitCode).toBe(0);
 expect(migrateAgentV1({home,entryDirectory:entry,platform:"darwin"})).toBe("current");
 writeFileSync(file,old.replace("<string>run</string>","<string>run</string><string>extra</string>"));
 expect(migrateAgentV1({home,entryDirectory:entry,platform:"darwin"})).toBe("unrecognised");
});

test("the real module end to end: a broken worktree script and a broken static import in the supervisor do not stop the daemon, which runs from its sealed snapshot and attests the fallback",async()=>{
 const {repo,module}=moduleCopy("module"),store=temp("store"),entry=join(temp("entry"),"e");
 put(repo,"a.txt","alpha\n");
 const options:ReplicaOptionsV1={worktree:repo,storeRoot:store,originId:"w1",groupId:"g1",pollMilliseconds:20,scanSeconds:5,persistMilliseconds:0};
 await seedV1(options);
 const check=Bun.spawnSync([process.execPath,join(module,"🔁️replica","📜️script.ts"),"self-check","--language","en"],{cwd:repo,env:cleanEnvironment(),stdout:"pipe",stderr:"pipe"});
 expect(check.exitCode,check.stdout.toString()+check.stderr.toString()).toBe(0);
 const digest=await codeDigestV1(module);
 expect((await sealCodeV1({root:repo,moduleRoot:module,digest,digestOf:codeDigestV1})).created).toBe(true);
 const installed=await maintainEntryV1({worktree:repo,moduleRoot:module,storeRoot:store,entryDirectory:entry});
 expect(installed.action).toBe("installed");
 writeFileSync(join(module,"🔁️replica","📜️script.ts"),"export const x=;\n");
 writeFileSync(join(module,"🔁️replica","🛟️supervisor","🟦️.ts"),"import \"./does-not-exist.ts\";\n");
 const proc=Bun.spawn(["sh",join(entry,"boot.sh"),"run"],{cwd:repo,stdout:"pipe",stderr:"pipe",env:cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:entry,PATH:`${dirname(process.execPath)}:${process.env.PATH??""}`,SEMIO_FLEET_ENTRY_EARLY_MS:"20000",SEMIO_FLEET_ENTRY_BACKOFF_MS:"200"})});
 running.push(proc);
 let out="";void (async()=>{for await(const chunk of proc.stdout)out+=Buffer.from(chunk).toString();})();void (async()=>{for await(const chunk of proc.stderr)out+=Buffer.from(chunk).toString();})();
 await until(()=>{try{const attestation=JSON.parse(readFileSync(join(store,"v1","origins","w1","attest.json"),"utf8")) as {fallback?:{guard:string;source:string}};return attestation.fallback?.guard==="code-fallback";}catch{return false;}},120_000).catch(error=>{throw Error(`${error.message}\nstate ${JSON.stringify(readEntryStateV1(entry))}\noutput ${out.slice(-3000)}`);});
 const attestation=JSON.parse(readFileSync(join(store,"v1","origins","w1","attest.json"),"utf8")) as {code:string;fallback:{source:string}};
 expect(attestation.code).toBe(digest);expect(attestation.fallback.source).toBe("snapshot");
 expect(readEntryStateV1(entry)!.source).toBe("snapshot");
 proc.kill("SIGTERM");
 expect(await Promise.race([proc.exited,Bun.sleep(30_000).then(()=>"hung")])).not.toBe("hung");
 void basename;void out;
});

test("a healthy daemon installs the boot program of the code it runs, once at start, and reports a refused update as the failure kind entry-boot",async()=>{
 const {repo,module}=moduleCopy("healthy"),store=temp("store"),entry=join(temp("entry"),"e");
 put(repo,"a.txt","alpha\n");
 const options:ReplicaOptionsV1={worktree:repo,storeRoot:store,originId:"h1",groupId:"g1",pollMilliseconds:10,scanSeconds:1,debounceMilliseconds:5,persistMilliseconds:0,attestMilliseconds:100,restartStableMilliseconds:100,restartJitterMilliseconds:0,minimumUptimeMilliseconds:0,viewMilliseconds:300,viewDebounceMilliseconds:50,logFiles:[],codeRoot:module,gitState:async()=>({present:true,head:"refs/heads/main",commit:"a".repeat(40),indexTree:"c".repeat(40)}),gitView:async()=>null,selfCheck:async()=>({ok:true}),entryDirectory:entry,entryMilliseconds:400};
 await seedV1(options);
 const controller=new AbortController(),events:ReplicaEventV1[]=[],done=runV1(options,controller.signal,event=>events.push(event));
 await until(()=>existsSync(join(entry,"entry.json")),60_000);
 const manifest=JSON.parse(readFileSync(join(entry,"entry.json"),"utf8"));
 requireEntryShapeV1("EntryManifest",manifest,"manifest");
 await until(()=>events.some(event=>event.event==="sync"&&event.stage==="entry"),30_000);
 const source=join(module,"🔁️replica","🥾️entry"),mjs=readdirSync(source).find(name=>extname(name)===".mjs")!;
 writeFileSync(join(source,mjs),readFileSync(join(source,mjs),"utf8").replace(/export const bootVersionV1=\d+;/u,"export const bootVersionV1=99;").replace("process.on(\"SIGTERM\",()=>{process.exit(0);});","process.on(\"SIGTERM\",()=>{process.exit(9);});"));
 await until(()=>events.some(event=>event.event==="error"&&event.stage==="entry"),60_000);
 expect(events.find(event=>event.event==="error"&&event.stage==="entry")!.message).toContain("refused-selftest");
 expect(JSON.parse(readFileSync(join(entry,"entry.json"),"utf8")).bootVersion).toBe(manifest.bootVersion);
 controller.abort();await done;
});

test("the Windows entry shim keeps the output of the boot program in a size-limited log beside it (checked as text, simulated: no PowerShell here)",()=>{
 const text=readFileSync(join(sourceDirectory,"🔵️.ps1"),"utf8");
 expect(text).toContain("$log = Join-Path $dir 'run.log'");
 expect(text).toContain("& $Runtime $Program @Rest 2>&1 | ForEach-Object");
 expect(text).toContain("Write-Log $text");
 expect(text).toContain("-gt 8MB");
 expect(text).toContain("-Tail 20000");
 expect(text.indexOf("Limit-Log\n")).toBeLessThan(text.indexOf("function Get-CachedBun"));
 expect(text).toContain("exit $code");
});

test("the boot program judges an order file with the rows of the supervisor fixture, like the stage and the Rust twin",async()=>{
 const {directiveVerdictV1,bootRefreshDueV1}=await import("../🟨️.mjs");
 const rows=(JSON.parse(readFileSync(join(sourceDirectory,"..","🛟️supervisor","🧪️tests","🧫️fixtures","🔣️.json"),"utf8")) as {directive:{name:string;present:boolean;content?:unknown;originId:string;handled:number;expected:string}[]}).directive;
 expect(rows.length).toBeGreaterThan(10);
 for(const row of rows){const got=directiveVerdictV1(row.present?row.content:undefined,row.originId,row.handled);expect(got.kind==="refused"?`refused-${got.why}`:got.kind,row.name).toBe(row.expected);}
 expect(bootRefreshDueV1(temp("no-manifest"),"a",1,"/x/boot.mjs")).toBe(false);
});

test("a boot cycle brings an installed native binary forward to the newest published one, for the auto engine and for the rust engine unless a binary is pinned, never for script, so a directed restart upgrades a machine whose own daemon cannot",async()=>{
 const box=sandbox("adopt",{store:true}),limits={...limitsV1({}),gateMs:20_000},environment=cleanEnvironment(),counter=join(box.base,"calls.txt"),file=join(box.entry,"native","repo"),source=join(box.base,"binary"),sources="e".repeat(64);
 const body=reporting(sources,counter,"# published"),old=reporting(null,counter,"# old");
 expect(await adoptNativeV1(box.entry,box.store,environment,limits)).toBe("none");
 writeFileSync(source,old);
 expect((await stageNativeV1(box.entry,source,environment,limits)).action).toBe("staged");
 const installedAt=Math.floor(statSync(file).mtimeMs);
 writeFileSync(source,body);
 publishNativeV1(box.store,source,{sourceDigest:sources,publisher:"g1-m01",nowMs:installedAt+10_000});
 expect(await adoptNativeV1(box.entry,undefined,environment,limits)).toBe("none");
 writeFileSync(join(box.entry,"engine"),"script\n");
 expect(await adoptNativeV1(box.entry,box.store,environment,limits)).toBe("none");
 expect(readFileSync(file,"utf8")).toBe(old);
 writeFileSync(join(box.entry,"engine"),"rust\n");
 expect(await adoptNativeV1(box.entry,box.store,{...environment,SEMIO_FLEET_REPO:"/pinned/binary"},limits)).toBe("none");
 expect(readFileSync(file,"utf8")).toBe(old);
 const verdict=await adoptNativeV1(box.entry,box.store,environment,limits);
 expect(verdict).toBe("staged");
 expect(readFileSync(file,"utf8")).toBe(body);
 rmSync(join(box.entry,"engine"));
});

test("a directive in the origin folder stops the daemon gracefully, the boot stage ends 75 with a bilingual outcome, the shim starts it again in place, the new boot stage confirms it and never runs the same sequence twice",async()=>{
 const box=sandbox("directive"),origin=join(box.store,"v1","origins","w1"),extra={SEMIO_FLEET_ENTRY_DIRECTIVE_MS:"100"};
 mkdirSync(origin,{recursive:true});
 const shim=startShim(box,extra);
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running");
 writeFileSync(join(origin,"supervisor-restart.json"),JSON.stringify({version:1,originId:"w1",by:"g1-server",sequence:5,wallMs:Date.now(),reason:"store guard latched",drainMs:3000}));
 await until(()=>existsSync(join(origin,"supervisor-outcome.json")));
 await until(()=>(JSON.parse(readFileSync(join(origin,"supervisor-outcome.json"),"utf8")) as {state:string}).state==="restarted",60_000);
 const outcome=JSON.parse(readFileSync(join(origin,"supervisor-outcome.json"),"utf8")) as Record<string,unknown>;
 expect(outcome).toMatchObject({state:"restarted",sequence:5,by:"g1-server",classification:"directed-restart"});
 expect((outcome.message as {en:string;de:string}).de).toContain("Neustart");
 expect(shim.out()).toContain("asked to be started again");
 expect(existsSync(join(box.repo,".cache","f","boot","loop-blocked-restart.json"))).toBe(false);
 expect(JSON.parse(readFileSync(join(box.repo,".cache","f","boot","directed-handled.json"),"utf8"))).toEqual({version:1,sequence:5});
 await until(()=>phaseOf(box)==="running");
 await Bun.sleep(1500);
 expect(shim.proc.exitCode,"a handled sequence must not stop the daemon again").toBeNull();
 expect(await stopShim(shim)).not.toBe(75);
});

test("a daemon that finds its worktree held (74) is not restarted in a loop: the shim waits for the live holder and starts again only when it has ended",async()=>{
 const box=sandbox("held"),lock=join(box.repo,".cache","f","daemon.lock"),runs=join(box.base,"runs.txt");
 writeFileSync(join(box.entry,"boot.mjs"),`import {appendFileSync} from "node:fs";\nappendFileSync(${JSON.stringify(runs)},"run\\n");\nprocess.exit(74);\n`);
 const holder=Bun.spawn(["sleep","300"],{stdout:"ignore",stderr:"ignore"});
 mkdirSync(dirname(lock),{recursive:true});
 const beat=setInterval(()=>{writeFileSync(lock,JSON.stringify({version:1,pid:holder.pid,hb:true}));},200);
 writeFileSync(lock,JSON.stringify({version:1,pid:holder.pid,hb:true}));
 const shim=startShim(box,{SEMIO_BOOT_HELD_POLL_SECONDS:"1",SEMIO_BOOT_HELD_MIN_SECONDS:"2"});
 try{
  await until(()=>shim.out().includes("(74)"),15_000);
  await Bun.sleep(5000);
  expect(readFileSync(runs,"utf8").split("\n").filter(line=>line==="run")).toHaveLength(1);
  expect(shim.out().split("waiting for it to end").length-1).toBe(1);
  expect(shim.proc.exitCode).toBeNull();
  holder.kill("SIGKILL");
  await until(()=>readFileSync(runs,"utf8").split("\n").filter(line=>line==="run").length>=2,15_000);
 }finally{clearInterval(beat);holder.kill("SIGKILL");if(shim.proc.exitCode===null)await stopShim(shim);}
});

test("a directive is refused while the worktree entry does not import: the daemon keeps running, the outcome and the state name the refusal in both languages",async()=>{
 const box=sandbox("refused-swap"),origin=join(box.store,"v1","origins","w1"),extra={SEMIO_FLEET_ENTRY_DIRECTIVE_MS:"100"};
 mkdirSync(origin,{recursive:true});
 const shim=startShim(box,extra);
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running");
 writeFileSync(join(box.repo,...relative.split("/"),"🔁️replica","🛟️supervisor","🟦️.ts"),'import {gone} from "./absent.ts";\nexport const x=gone;\n');
 writeFileSync(join(origin,"supervisor-restart.json"),JSON.stringify({version:1,originId:"w1",by:"g1-server",sequence:6,wallMs:Date.now(),reason:"swap to broken code",drainMs:3000}));
 await until(()=>existsSync(join(origin,"supervisor-outcome.json"))&&(JSON.parse(readFileSync(join(origin,"supervisor-outcome.json"),"utf8")) as {state:string}).state==="refused",60_000);
 const outcome=JSON.parse(readFileSync(join(origin,"supervisor-outcome.json"),"utf8")) as {message:{en:string;de:string}};
 expect(outcome.message.en).toContain("does not import");expect(outcome.message.de).toContain("nicht importieren");
 const state=readEntryStateV1(box.entry) as {phase:string;finding?:{code:string;en:string;de:string}};
 expect(state.phase).toBe("running");expect(state.finding?.code).toBe("swap-refused");
 expect(state.finding?.en).toContain("stays");expect(state.finding?.de).toContain("bleibt");
 expect(shim.proc.exitCode).toBeNull();
 expect(await stopShim(shim)).not.toBe(75);
});

test("an installed boot program of a higher version makes the running one stop its daemon and end 75 so that the shim starts it again from the new program in place, and the old one never refreshes twice",async()=>{
 const box=sandbox("refresh"),extra={SEMIO_FLEET_ENTRY_REFRESH_MS:"100"};
 const shim=startShim(box,extra);
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running");
 await Bun.sleep(600);
 expect(shim.proc.exitCode).toBeNull();
 const newer=installWith(makeSource(join(box.base,"src2"),{version:99,variant:"newer"}),box.entry,box.repo,box.store);
 expect(newer.result.action,newer.result.reason).toBe("installed");
 await until(()=>shim.out().includes("asked to be started again"),60_000);
 expect(shim.out()).toContain("A newer boot program is installed");
 expect(shim.proc.exitCode,"the shim stays: it starts the boot program again itself").toBeNull();
 await stopShim(shim);
});

test("the boot self-test bounds grow with the load per core instead of assuming an idle machine",async()=>{
 const {selfTestScaleV1}=await import("../🟨️.mjs");
 expect([selfTestScaleV1(0,10),selfTestScaleV1(9.9,10),selfTestScaleV1(10.1,10),selfTestScaleV1(47,10),selfTestScaleV1(5000,10),selfTestScaleV1(3,0)]).toEqual([1,1,2,5,10,3]);
});

const nativeBeatProgram=(turns:boolean):string=>`import {mkdirSync,writeFileSync} from "node:fs";\nimport {join} from "node:path";\nconst root=process.env.SEMIO_FLEET_BOOT_ROOT,boot=join(root,".cache","f","boot");\nmkdirSync(boot,{recursive:true});\nwriteFileSync(join(root,"native.txt"),"ran");\nwriteFileSync(join(boot,"ready.json"),JSON.stringify({pid:process.pid,waiting:false}));\nlet turns=1;const beat=()=>{${turns?"turns++;":""}writeFileSync(join(boot,"beat.json"),JSON.stringify({version:1,pid:process.pid,parent:process.ppid,startedMs:Date.now(),wallMs:Date.now(),phase:"run",base:root,source:"worktree",lagMs:5000,activity:"idle",turns}));};\nbeat();setInterval(beat,100);\n`;

test("a native daemon whose first turn outlasts the kill limit while its beat continues survives, one without progress for the native limit is ended, and one whose turns advance is not",async()=>{
 const run=async(label:string,turns:boolean,nativeKill:string)=>{
  const box=sandbox(label),bin=join(box.base,"bin");
  mkdirSync(bin,{recursive:true});
  const script=join(bin,"native.mjs"),fake=join(bin,"repo");
  writeFileSync(script,nativeBeatProgram(turns));writeFileSync(fake,`#!/bin/sh\nexec "${process.execPath}" "${script}" "$@"\n`);chmodSync(fake,0o755);
  writeFileSync(join(box.entry,"engine"),"rust\n");
  const shim=startShim(box,{SEMIO_FLEET_REPO:fake,SEMIO_FLEET_ENTRY_KILL_MS:"1000",SEMIO_FLEET_ENTRY_NATIVE_KILL_MS:nativeKill,SEMIO_FLEET_ENTRY_EARLY_MS:"200"});
  await until(()=>phaseOf(box)==="running");
  await new Promise(resolve=>setTimeout(resolve,3500));
  const ended=existsSync(join(box.repo,".cache","f","boot","loop-blocked-restart.json"));
  await stopShim(shim);
  return ended;
 };
 expect(await run("native-slow-first-turn",false,"600000")).toBe(false);
 expect(await run("native-no-progress",false,"1500")).toBe(true);
 expect(await run("native-progress",true,"1500")).toBe(false);
});

test("several identical kills in a row become a boot fault record of the origin in the store and fewer do not",async()=>{
 const box=sandbox("fault",{store:true}),limits={...limitsV1({}),faultCount:3};
 mkdirSync(join(box.store,"v1","origins","w1"),{recursive:true});
 const attempt=(seconds:number)=>({source:"worktree",digest:null,outcome:`exit 137 (the event loop was blocked for ${seconds} s)`,atMs:1});
 expect(await recordBootFaultV1(box.repo,[attempt(121),attempt(122)],limits)).toBeNull();
 const record=await recordBootFaultV1(box.repo,[{source:"worktree",digest:null,outcome:"exit 0",atMs:1},attempt(121),attempt(125),attempt(130)],limits);
 expect(record).toMatchObject({count:3,reason:"exit 137 (the event loop was blocked for 130 s)"});
 const written=JSON.parse(readFileSync(join(box.store,"v1","origins",record!.originId,"boot-fault.json"),"utf8"));
 expect(written).toMatchObject({version:1,count:3,originId:record!.originId});
 expect(await recordBootFaultV1(box.repo,[attempt(1),attempt(2),{source:"worktree",digest:null,outcome:"exit 0",atMs:1}],limits)).toBeNull();
});

test("the code seals of the entry directory are pruned to the newest three before a start, the staging of an hour ago goes and a file stays",()=>{
 const box=sandbox("prune"),base=join(box.entry,"code");
 mkdirSync(base,{recursive:true});
 const names=["1","2","3","4","5"].map(letter=>letter.repeat(64));
 names.forEach((name,index)=>{mkdirSync(join(base,name));writeFileSync(join(base,name,"f"),"x");const at=new Date(Date.now()-(10-index)*86_400_000);utimesSync(join(base,name),at,at);});
 mkdirSync(join(base,".tmp-old"));const old=new Date(Date.now()-7_200_000);utimesSync(join(base,".tmp-old"),old,old);writeFileSync(join(base,"note.txt"),"keep");
 pruneSnapshots(box.entry,3);
 expect(names.map(name=>existsSync(join(base,name)))).toEqual([false,false,true,true,true]);
 expect(existsSync(join(base,".tmp-old"))).toBe(false);expect(existsSync(join(base,"note.txt"))).toBe(true);
});

test("a gate program beside a schema of another gate version is refused and leaves the installed gate untouched, and a matching pair is refreshed",()=>{
 const meshReal=join(sourceDirectory,"..","🧷️sidecars","🕸️mesh"),tree=temp("gate-pair-tree"),from=join(tree,"🥾️entry"),mesh=temp("gate-pair-mesh"),environment=cleanEnvironment({SEMIO_FLEET_MESH_DIR:mesh,SEMIO_FLEET_ENTRY_DIR:temp("gate-pair-entry")});
 const target=join(tree,"🧷️sidecars","🕸️mesh"),program=readFileSync(join(meshReal,"🟨️.mjs"),"utf8"),schema=JSON.parse(readFileSync(join(meshReal,"🧬️schema","🔣️.json"),"utf8"));
 mkdirSync(join(target,"🧬️schema"),{recursive:true});mkdirSync(from,{recursive:true});writeFileSync(join(target,"🟨️.mjs"),program);
 const old={"mesh.mjs":"// old gate\n","mesh-schema.json":"{}\n"};for(const [name,body] of Object.entries(old))writeFileSync(join(mesh,name),body);
 const version=Number(/export const meshGateVersionV1=(\d+);/u.exec(program)?.[1]);
 expect(schema.definitions.Policy.const.gateVersion,"the schema names the gate version of its program").toBe(version);
 for(const stale of [version-1,undefined]){
  const mixed=structuredClone(schema);if(stale===undefined)delete mixed.definitions.Policy.const.gateVersion;else mixed.definitions.Policy.const.gateVersion=stale;
  writeFileSync(join(target,"🧬️schema","🔣️.json"),JSON.stringify(mixed,null,1));
  const refused=refreshGateV1({from,environment});
  expect(refused.action).toBe("refused");expect(refused.reason).toContain("version");
  for(const [name,body] of Object.entries(old))expect(readFileSync(join(mesh,name),"utf8"),`${name} stays`).toBe(body);
 }
 writeFileSync(join(target,"🧬️schema","🔣️.json"),JSON.stringify(schema,null,1));
 expect(refreshGateV1({from,environment})).toEqual({action:"refreshed"});
});

test("a gate source that travels beside the staged boot program (the channel path) refreshes the installed gate, and a refusal names exit, signal and stderr",()=>{
 const meshReal=join(sourceDirectory,"..","🧷️sidecars","🕸️mesh"),from=temp("gate-staged"),mesh=temp("gate-staged-mesh"),environment=cleanEnvironment({SEMIO_FLEET_MESH_DIR:mesh,SEMIO_FLEET_ENTRY_DIR:temp("gate-staged-entry")});
 const bundled=join(from,"mesh-source");mkdirSync(join(bundled,"🧬️schema"),{recursive:true});
 writeFileSync(join(bundled,"🧬️schema","🔣️.json"),readFileSync(join(meshReal,"🧬️schema","🔣️.json")));writeFileSync(join(bundled,"🟨️.mjs"),readFileSync(join(meshReal,"🟨️.mjs")));
 writeFileSync(join(mesh,"mesh.mjs"),"// old\n");writeFileSync(join(mesh,"mesh-schema.json"),"{}\n");
 expect(refreshGateV1({from,environment}).action).toBe("refreshed");
 expect(readFileSync(join(mesh,"mesh.mjs"),"utf8")).toContain("meshGateV1");
 writeFileSync(join(bundled,"🟨️.mjs"),`export const meshGateVersionV1=${/export const meshGateVersionV1=(\d+);/u.exec(readFileSync(join(meshReal,"🟨️.mjs"),"utf8"))![1]};process.stderr.write("boom\\n");process.exit(3);\n`);
 const refused=refreshGateV1({from,environment});
 expect(refused.action).toBe("refused");expect(refused.reason).toContain("exit 3");expect(refused.reason).toContain("boom");expect(readFileSync(join(mesh,"mesh.mjs"),"utf8")).toContain("meshGateV1");
});

test("a rebaseline order is honoured by the boot program: it leaves the receive-only marker of the stage before the daemon stops and records the sequence as handled",async()=>{
 const box=sandbox("rebaseline-order"),origin=join(box.store,"v1","origins","w1"),extra={SEMIO_FLEET_ENTRY_DIRECTIVE_MS:"100"};
 mkdirSync(origin,{recursive:true});
 const shim=startShim(box,extra);
 await until(()=>ranOf(box).startsWith("worktree")&&phaseOf(box)==="running");
 writeFileSync(join(origin,"supervisor-restart.json"),JSON.stringify({version:1,originId:"w1",by:"heal-g1-server",sequence:7,wallMs:Date.now(),reason:"out of the mesh for days",drainMs:3000,mode:"rebaseline"}));
 await until(()=>existsSync(join(box.repo,".cache","f","boot","rebaseline.json")),60_000);
 expect(JSON.parse(readFileSync(join(box.repo,".cache","f","boot","rebaseline.json"),"utf8"))).toMatchObject({version:1,sequence:7,by:"heal-g1-server"});
 await until(()=>existsSync(join(origin,"supervisor-outcome.json"))&&(JSON.parse(readFileSync(join(origin,"supervisor-outcome.json"),"utf8")) as {state:string}).state==="restarted",60_000);
 expect(JSON.parse(readFileSync(join(box.repo,".cache","f","boot","directed-handled.json"),"utf8"))).toEqual({version:1,sequence:7});
 await stopShim(shim);
});

test("the boot program puts the sealed gate back when an older provisioner overwrote it, never replaces a gate of a higher gate version and does nothing without a sealed source",()=>{
 const meshReal=join(sourceDirectory,"..","🧷️sidecars","🕸️mesh"),from=temp("gate-restore-from"),entry=temp("gate-restore-entry"),mesh=temp("gate-restore-mesh"),environment=cleanEnvironment({SEMIO_FLEET_MESH_DIR:mesh,SEMIO_FLEET_ENTRY_DIR:entry});
 expect(restoreGateV1({entry,environment})).toEqual({action:"no-source"});
 const bundled=join(from,"mesh-source");mkdirSync(join(bundled,"🧬️schema"),{recursive:true});
 const program=readFileSync(join(meshReal,"🟨️.mjs"),"utf8");
 writeFileSync(join(bundled,"🧬️schema","🔣️.json"),readFileSync(join(meshReal,"🧬️schema","🔣️.json")));writeFileSync(join(bundled,"🟨️.mjs"),program);
 writeFileSync(join(mesh,"mesh.mjs"),"// an older gate\n");writeFileSync(join(mesh,"mesh-schema.json"),"{}\n");
 expect(refreshGateV1({from,environment,entry}).action).toBe("refreshed");
 const refreshed=readFileSync(join(mesh,"mesh.mjs"),"utf8"),refreshedSchema=readFileSync(join(mesh,"mesh-schema.json"),"utf8");
 expect(readFileSync(join(mesh,...readerInstalled.split("/")))).toEqual(readFileSync(readerSource));
 expect(existsSync(join(entry,"gate","verified.json"))).toBe(true);expect(restoreGateV1({entry,environment})).toEqual({action:"current"});
 writeFileSync(join(mesh,"mesh.mjs"),"// the gate that an old provisioner of old worktree code writes\n");writeFileSync(join(mesh,"mesh-schema.json"),"{}\n");rmSync(join(mesh,"💽️statfs"),{recursive:true});
 expect(restoreGateV1({entry,environment})).toEqual({action:"restored"});expect(readFileSync(join(mesh,...readerInstalled.split("/")))).toEqual(readFileSync(readerSource));
 expect(readFileSync(join(mesh,"mesh.mjs"),"utf8")).toBe(refreshed);expect(readFileSync(join(mesh,"mesh-schema.json"),"utf8")).toBe(refreshedSchema);
 const newer=refreshed.replace(/export const meshGateVersionV1=\d+;/u,"export const meshGateVersionV1=999;");
 writeFileSync(join(mesh,"mesh.mjs"),newer);
 expect(restoreGateV1({entry,environment})).toEqual({action:"newer-kept"});expect(readFileSync(join(mesh,"mesh.mjs"),"utf8")).toBe(newer);
 rmSync(join(mesh,"mesh.mjs"));expect(restoreGateV1({entry,environment})).toEqual({action:"absent"});
});

test("the boot program prunes the runs of the worktree by the one bound of the product schema: the newest 32 stay, clean runs go after 3 days, failed and record-less ones after 14, a live run never, and nothing without the schema",()=>{
 const worktree=temp("runs-prune"),base=join(worktree,".cache","f","runs"),schemaFile=join(worktree,"🧰️framework","🛍️products","🦑️repo","🔨️modules","📚️library","🏗️build","🌡️host-capacity","🧹️disk-recovery","🧬️schema","🔣️.json"),real=join(sourceDirectory,"..","..","..","..","..","..","..","🧰️framework","🛍️products","🦑️repo","🔨️modules","📚️library","🏗️build","🌡️host-capacity","🧹️disk-recovery","🧬️schema","🔣️.json");
 const DAY=86_400_000,now=Date.now(),id=(index:number)=>`20261101T0000000${String(index).padStart(2,"0")}Z-${1000+index}-abcdef`.replace(/(\d{8}T)0000000(\d\d)Z/u,"$100000$2000Z");
 const run=(name:string,days:number,record:object|null)=>{const directory=join(base,name);mkdirSync(directory,{recursive:true});if(record!==null)writeFileSync(join(directory,"run.json"),JSON.stringify(record));writeFileSync(join(directory,"output.log"),"x");const at=new Date(now-days*DAY);utimesSync(join(directory,"output.log"),at,at);utimesSync(directory,at,at);if(record!==null)utimesSync(join(directory,"run.json"),at,at);};
 const clean={state:"finished",exitCode:0,pid:1},failed={state:"finished",exitCode:1,pid:1};
 const names=Array.from({length:36},(_,index)=>`2026110${String(1+Math.floor(index/10))}T0000000${String(index%10)}0Z-${2000+index}-abcde${index%10}`.slice(0,0)||`20261101T${String(index).padStart(2,"0")}0000000Z-${2000+index}-abcdef`);
 names.forEach((name,index)=>run(name,4+index*0.01,clean));
 run("20261102T000000000Z-3001-abcdef",5,failed);run("20261102T000000001Z-3002-abcdef",20,failed);run("20261102T000000002Z-3003-abcdef",20,null);run("20261102T000000003Z-3004-abcdef",30,{state:"running",pid:4242,startedAtMs:1});
 expect(pruneRunsV1(worktree,now,()=>true)).toEqual([]);
 mkdirSync(dirname(schemaFile),{recursive:true});copyFileSync(real,schemaFile);
 const gone=pruneRunsV1(worktree,now,pid=>pid===4242);
 expect(gone).toEqual(expect.arrayContaining(names.slice(32)));expect(names.slice(0,32).some(name=>gone.includes(name))).toBe(false);expect(gone).toContain("20261102T000000001Z-3002-abcdef");expect(gone).toContain("20261102T000000002Z-3003-abcdef");
 expect(gone).not.toContain("20261102T000000000Z-3001-abcdef");expect(gone).not.toContain("20261102T000000003Z-3004-abcdef");
 expect(existsSync(join(base,"20261102T000000003Z-3004-abcdef"))).toBe(true);expect(existsSync(join(base,names[0]!))).toBe(true);expect(existsSync(join(base,names[35]!))).toBe(false);
 const bound=JSON.parse(readFileSync(schemaFile,"utf8")).definitions.Bounds.const.runRecords;
 expect(bound).toMatchObject({keepNewest:32,maximumAgeMilliseconds:3*DAY,failedMaximumAgeMilliseconds:14*DAY});
 expect(selectRunFoldersV1([{name:"20261101T000000000Z-1-abcdef",newestMs:now,record:null}],now+100*DAY,bound,()=>false)).toEqual([]);
});

test("the self-test scale follows the load average per core, never above 10 and never below the floor that a caller sets for a burst of load the average does not show yet",()=>{
 expect(selfTestScaleV1(0.2,8,{})).toBe(1);expect(selfTestScaleV1(40,8,{})).toBe(5);expect(selfTestScaleV1(400,8,{})).toBe(10);
 expect(selfTestScaleV1(0.2,8,{SEMIO_FLEET_ENTRY_SELFTEST_SCALE:"10"})).toBe(10);expect(selfTestScaleV1(40,8,{SEMIO_FLEET_ENTRY_SELFTEST_SCALE:"2"})).toBe(5);
 expect(selfTestScaleV1(0.2,8,{SEMIO_FLEET_ENTRY_SELFTEST_SCALE:"nonsense"})).toBe(1);
});

test("the watchdog ends a boot program that makes no progress, names its step, and never touches one that is slow but advances or alive",async()=>{
 const entry=temp("watchdog"),block=(milliseconds:number,advance:boolean)=>{const end=Date.now()+milliseconds;let last=Date.now();while(Date.now()<end){if(advance&&Date.now()-last>40){bootProgressV1();last=Date.now();}}};
 writeFileSync(join(entry,"state.json"),JSON.stringify({bootVersion:34,step:"adopt-native",stepSinceMs:Date.now()-5000}));
 const slow=startWatchdogV1({entry,stallMs:300,pollMs:20,kill:false});
 await new Promise(done=>setTimeout(done,100));
 block(900,true);await new Promise(done=>setTimeout(done,200));
 expect(existsSync(join(entry,"stall.json"))).toBe(false);
 await new Promise(done=>setTimeout(done,900));
 expect(existsSync(join(entry,"stall.json"))).toBe(false);
 block(900,false);
 for(let index=0;index<50&&!existsSync(join(entry,"stall.json"));index++)await new Promise(done=>setTimeout(done,50));
 slow.stop();
 const record=JSON.parse(readFileSync(join(entry,"stall.json"),"utf8"));
 expect(record).toMatchObject({version:1,pid:process.pid,step:"adopt-native",bootVersion:34});expect(record.stalledMs).toBeGreaterThanOrEqual(300);
 expect(record.reason.en).toContain("adopt-native");expect(record.reason.de).toContain("adopt-native");
});

test("a new gate whose status would block on a wedged file passes the check of the boot program on the spot, because its status answers within its own limit and names the blocked step",()=>{
 const meshReal=join(sourceDirectory,"..","🧷️sidecars","🕸️mesh"),from=temp("gate-wedge-from"),mesh=temp("gate-wedge-mesh"),entry=temp("gate-wedge-entry"),environment=cleanEnvironment({SEMIO_FLEET_MESH_DIR:mesh,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_PARTS_MS:"2000"});
 const bundled=join(from,"mesh-source");mkdirSync(join(bundled,"🧬️schema"),{recursive:true});
 writeFileSync(join(bundled,"🧬️schema","🔣️.json"),readFileSync(join(meshReal,"🧬️schema","🔣️.json")));writeFileSync(join(bundled,"🟨️.mjs"),readFileSync(join(meshReal,"🟨️.mjs")));
 writeFileSync(join(mesh,"mesh.mjs"),"// the old gate\n");writeFileSync(join(mesh,"mesh-schema.json"),"{}\n");
 expect(spawnSync("mkfifo",[join(entry,"state.json")]).status).toBe(0);
 const started=Date.now(),result=refreshGateV1({from,environment,entry});
 expect(result.action,JSON.stringify(result)).toBe("refreshed");expect(Date.now()-started).toBeLessThan(60_000);
 expect(readFileSync(join(mesh,"mesh.mjs"),"utf8")).toContain("meshStatusPartsV1");
});

test("the leftovers of the replica tmp folder are cleared before a start, only that folder and only while no daemon of the worktree is alive",()=>{
 const worktree=temp("tmp-clear"),tmp=join(worktree,".cache","f","tmp"),other=join(worktree,".cache","f","keep.txt");
 mkdirSync(join(tmp,"half-copied"),{recursive:true});writeFileSync(join(tmp,"half-copied","big.part"),"x".repeat(50_000));writeFileSync(join(tmp,"loose"),"y");writeFileSync(other,"keep");
 writeFileSync(join(worktree,".cache","f","daemon.lock"),JSON.stringify({pid:4242}));
 expect(clearReplicaTmpV1(worktree,pid=>pid===4242)).toBeNull();expect(existsSync(join(tmp,"loose"))).toBe(true);
 expect(clearReplicaTmpV1(worktree,()=>false)).toBe(2);
 expect(readdirSync(tmp)).toEqual([]);expect(existsSync(tmp)).toBe(true);expect(readFileSync(other,"utf8")).toBe("keep");
 expect(clearReplicaTmpV1(worktree,()=>false)).toBe(0);expect(clearReplicaTmpV1(temp("tmp-none"),()=>false)).toBe(0);
 const held=temp("lock-kinds"),lockFile=join(held,".cache","f","daemon.lock");mkdirSync(join(held,".cache","f","tmp"),{recursive:true});writeFileSync(join(held,".cache","f","tmp","loose"),"x");
 expect(lockHolderV1(held)).toEqual({state:"absent",pid:null});
 writeFileSync(lockFile,JSON.stringify({pid:4242,startMs:1}));expect(lockHolderV1(held)).toEqual({state:"record",pid:4242});
 writeFileSync(lockFile,"{}");expect(lockHolderV1(held)).toEqual({state:"invalid",pid:null});
 rmSync(lockFile);expect(Bun.spawnSync(["mkfifo",lockFile]).exitCode).toBe(0);
 const started=Date.now();expect(lockHolderV1(held)).toEqual({state:"not-regular",pid:null,kind:"fifo"});expect(clearReplicaTmpV1(held,()=>false),"a lock that is no regular file keeps the folder").toBeNull();expect(Date.now()-started).toBeLessThan(2000);
 expect(existsSync(join(held,".cache","f","tmp","loose"))).toBe(true);
});

test("a running native daemon takes a newly published native binary by itself after its self-check, once per published binary, and not while it starts",async()=>{
 const box=sandbox("takeover",{store:true}),limits={...limitsV1({}),gateMs:20_000},environment=cleanEnvironment(),file=join(box.entry,"native","repo"),source=join(box.base,"binary"),started=join(box.repo,"started.txt");
 const daemon=(tag:string,digest:string)=>`#!/bin/sh\nif [ "$1 $2" = "replica self-check" ]; then echo '{"ok":true,"digest":"${digest}"}'; exit 0; fi\nmkdir -p "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot"\necho ${tag} >> "${started}"\nprintf '{"pid":%s,"waiting":false}' "$$" > "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot/ready.json"\ntrap 'exit 0' TERM INT\nwhile :; do sleep 0.1; done\n`;
 const first="c".repeat(64),second="d".repeat(64),lines=()=>existsSync(started)?readFileSync(started,"utf8").trim().split("\n"):[];
 writeFileSync(source,daemon("old",first));
 expect((await stageNativeV1(box.entry,source,environment,limits)).action).toBe("staged");
 const shim=startShim(box,{SEMIO_FLEET_ENTRY_EARLY_MS:"200",SEMIO_FLEET_ENTRY_TAKEOVER_MS:"400",SEMIO_FLEET_ENTRY_GATE_MS:"20000"});
 await until(()=>lines().length===1&&phaseOf(box)==="running",60_000);
 expect(lines()).toEqual(["old"]);
 await Bun.sleep(1500);expect(lines()).toEqual(["old"]);
 writeFileSync(source,daemon("new",second));
 expect(publishNativeV1(box.store,source,{sourceDigest:second,publisher:"g1-m01",nowMs:Date.now()+1000})).toBe(true);
 await until(()=>lines().length===2,60_000);
 expect(lines()).toEqual(["old","new"]);expect(readFileSync(join(box.entry,"native","repo.digest"),"utf8")).toBe(second);
 await Bun.sleep(2500);expect(lines()).toEqual(["old","new"]);
 expect<unknown>([0,143]).toContain(await stopShim(shim));
});

test("a running native daemon hands over to an installed binary that replaced the one it runs although the store holds nothing newer, once",async()=>{
 const box=sandbox("takeover-installed",{store:true}),limits={...limitsV1({}),gateMs:20_000},environment=cleanEnvironment(),source=join(box.base,"binary"),started=join(box.repo,"started.txt");
 const daemon=(tag:string,digest:string)=>`#!/bin/sh\nif [ "$1 $2" = "replica self-check" ]; then echo '{"ok":true,"digest":"${digest}"}'; exit 0; fi\nmkdir -p "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot"\necho ${tag} >> "${started}"\nprintf '{"pid":%s,"waiting":false}' "$$" > "$SEMIO_FLEET_BOOT_ROOT/.cache/f/boot/ready.json"\ntrap 'exit 0' TERM INT\nwhile :; do sleep 0.1; done\n`;
 const first="e".repeat(64),second="f".repeat(64),lines=()=>existsSync(started)?readFileSync(started,"utf8").trim().split("\n"):[];
 writeFileSync(source,daemon("old",first));
 expect((await stageNativeV1(box.entry,source,environment,limits)).action).toBe("staged");
 const shim=startShim(box,{SEMIO_FLEET_ENTRY_EARLY_MS:"200",SEMIO_FLEET_ENTRY_TAKEOVER_MS:"400",SEMIO_FLEET_ENTRY_GATE_MS:"20000"});
 await until(()=>lines().length===1&&phaseOf(box)==="running",60_000);
 await Bun.sleep(1500);expect(lines()).toEqual(["old"]);
 writeFileSync(source,daemon("new",second));
 expect((await stageNativeV1(box.entry,source,environment,limits)).action).toBe("staged");
 await until(()=>lines().length===2,60_000);
 expect(lines()).toEqual(["old","new"]);
 await Bun.sleep(2500);expect(lines()).toEqual(["old","new"]);
 expect<unknown>([0,143]).toContain(await stopShim(shim));
});
