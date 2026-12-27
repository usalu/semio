import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {spawn,type ChildProcess} from "node:child_process";
import {endSandboxProcessesV1,processRowsV1,sandboxProcessesV1} from "./🧟️orphans/🪓️reap.mjs";
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {chmodSync,copyFileSync,cpSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,renameSync,rmSync,statSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {basename,dirname,extname,join,relative as relativePath,resolve,sep} from "node:path";
import {type EntryInstallPortV1,admitEntryScriptV1,entryDirectoryV1,entryGuardedV1,entryScriptPathV1,maintainEntryV1,migrateAgentV1,readEntryStateV1,requireEntryShapeV1} from "../🟦️.ts";

export const sourceDirectory=join(import.meta.dirname,".."),trampoline=join(sourceDirectory,"..","📜️script.ts"),supervisorFile=join(sourceDirectory,"..","🛟️supervisor","🟦️.ts");
export const relative="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree";
export const scratch:string[]=[],running:Bun.Subprocess[]=[];
let guard:ChildProcess|undefined;
/** 🛡️ Names a sandbox to the guard of this runner, a process of its own that ends what still runs below it when the runner ends in any way. */
export const guardSandboxV1=(path:string):void=>{
 if(guard===undefined){guard=spawn(process.execPath,[join(import.meta.dirname,"🧟️orphans","🪓️reap.mjs"),"watch"],{stdio:["pipe","ignore","ignore"],detached:true});guard.unref();(guard.stdin as unknown as {unref?():void}).unref?.();}
 guard.stdin!.write(path+"\n");
};
export const temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`entry-${label}-`));scratch.push(path);guardSandboxV1(path);const real=realpathSync(path);if(real!==path)guardSandboxV1(real);return path;};
/** 🧹️ Ends a test file: every shim and every process below a sandbox is ended, the sandboxes are removed, and a process that survives this fails the run. */
export const endSandboxesV1=async():Promise<void>=>{
 for(const proc of running)try{proc.kill("SIGKILL");}catch{}
 const roots=scratch.flatMap(path=>{try{return[...new Set([path,realpathSync(path)])];}catch{return[path];}});
 endSandboxProcessesV1(roots);
 let left=sandboxProcessesV1(processRowsV1(),roots,process.pid);
 for(let turn=0;left.length>0&&turn<50;turn++){await Bun.sleep(100);left=sandboxProcessesV1(processRowsV1(),roots,process.pid);}
 for(const path of scratch)rmSync(path,{recursive:true,force:true});
 if(left.length>0)throw Error("test processes left behind: "+left.join(", "));
};
export const put=(root:string,path:string,text:string):void=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
export const sha=(data:string|Uint8Array):string=>createHash("sha256").update(data).digest("hex");
export const until=async(condition:()=>boolean|Promise<boolean>,milliseconds=30_000):Promise<void>=>{const end=Date.now()+milliseconds;while(!await condition()){if(Date.now()>end)throw Error("Timed out");await Bun.sleep(20);}};
export const fixture=JSON.parse(readFileSync(join(import.meta.dirname,"🧫️fixtures","🔣️.json"),"utf8")) as {directories:{platform:string;home:string;env:Record<string,string>;expected:string}[];hashes:{text:string;sha256:string}[];decisions:{name:string;installed:number|null;source:number;identical:boolean;damaged:boolean;selfTestBroken:boolean;expected:string}[];guards:{name:string;source:string;admitted:boolean}[];reloads:{name:string;pid:"matching"|"different";token:"matching"|"different"|"absent"}[]};
export const closureInstalled="🧩️gate-closure/🟨️.mjs",closureSource=join(sourceDirectory,"..","🧷️sidecars","🕸️mesh","🧩️gate-closure","🟨️.mjs");
export const readerInstalled="💽️statfs/🟨️.mjs",readerSource=join(sourceDirectory,"..","..","..","..","..","..","🔨️modules","🏃️process","🆓️free-space","📖️statfs-reader","🟨️.mjs");
export const program=readdirSync(sourceDirectory).find(name=>extname(name)===".mjs")!;
export const cleanEnvironment=(extra:Record<string,string>={}):Record<string,string>=>{const environment:Record<string,string>={};for(const [name,value] of Object.entries(process.env))if(value!==undefined&&!name.startsWith("SEMIO_FLEET_")&&name!=="SEMIO_WORKSPACE_ROOT")environment[name]=value;return {...environment,...extra};};

export const makeSource=(directory:string,options:Readonly<{version?:number;variant?:string;broken?:boolean}>={}):string=>{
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
 mkdirSync(join(directory,"🧩️gate-closure"),{recursive:true});copyFileSync(closureSource,join(directory,...closureInstalled.split("/")));
 return join(directory,program);
};
export const installWith=(source:string,entry:string,worktree:string,store:string|null,...extra:string[]):{status:number;result:{action:string;reason?:string}}=>{
 const done=Bun.spawnSync([process.execPath,source,"install","--worktree",worktree,...store===null?[]:["--store",store],...extra],{env:cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_ENTRY_SELFTEST_SCALE:"10"}),stdout:"pipe",stderr:"pipe"});
 const out=done.stdout.toString().trim().split("\n").filter(line=>line.startsWith("{")).pop();
 return {status:done.exitCode??-1,result:out===undefined?{action:"none",reason:done.stderr.toString()}:JSON.parse(out) as {action:string;reason?:string}};
};

export const workingSupervisor=`import {mkdirSync,writeFileSync} from "node:fs";\nimport {join} from "node:path";\nif(process.argv.includes("--boot-child")){\nconst root=process.env.SEMIO_FLEET_BOOT_ROOT;\nmkdirSync(join(root,".cache","f","boot"),{recursive:true});\nwriteFileSync(join(root,"ran.txt"),process.env.SEMIO_FLEET_BOOT_SOURCE+" "+(process.env.SEMIO_FLEET_BOOT_BASE??""));\nwriteFileSync(join(root,".cache","f","boot","ready.json"),JSON.stringify({pid:process.pid,waiting:false}));\nprocess.on("SIGTERM",()=>{process.exit(0);});\nsetInterval(()=>{},1000);\n}\n`;

export type Sandbox=Readonly<{base:string;repo:string;entry:string;store:string;source:string}>;
export const sandbox=(label:string,options:Readonly<{supervisor?:string|null;script?:string;store?:boolean;worktree?:boolean}>={}):Sandbox=>{
 const base=temp(label),repo=join(base,"wt"),entry=join(base,"entry"),store=join(base,"store");
 if(options.worktree!==false){
  if(options.supervisor!==null)put(repo,`${relative}/🔁️replica/🛟️supervisor/🟦️.ts`,options.supervisor??workingSupervisor);
  put(repo,`${relative}/🔁️replica/📜️script.ts`,options.script??"export const fine=1;\n");
  put(repo,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/✋️holds/🔣️holds.json",JSON.stringify({version:1,holds:{}}));
  put(repo,".cache/f/machine.json",JSON.stringify({version:1,originId:"w1",groupId:"g1",storeRoot:store,key:"0".repeat(32)}));
 }
 if(options.store===true)mkdirSync(join(store,"v1","bootstrap","code"),{recursive:true});
 const source=makeSource(join(base,"src"));
 const installed=installWith(source,entry,repo,store);
 expect(installed.result.action,installed.result.reason).toBe("installed");
 return {base,repo,entry,store,source};
};

export const startShim=(box:Sandbox,extra:Record<string,string>={}):{proc:Bun.Subprocess<"ignore","pipe","pipe">;out:()=>string}=>{
 const proc=Bun.spawn(["sh",join(box.entry,"boot.sh"),"run"],{stdout:"pipe",stderr:"pipe",cwd:box.base,env:cleanEnvironment({SEMIO_FLEET_ENTRY_DIR:box.entry,SEMIO_FLEET_ENTRY_EARLY_MS:"5000",SEMIO_FLEET_ENTRY_READY_MS:"20000",SEMIO_FLEET_ENTRY_POLL_MS:"50",SEMIO_FLEET_ENTRY_BACKOFF_MS:"100",SEMIO_FLEET_ENTRY_BACKOFF_MAX_MS:"200",SEMIO_FLEET_ENTRY_GRACE_MS:"3000",SEMIO_FLEET_ENTRY_STORE_MS:"2000",PATH:`${dirname(process.execPath)}:${process.env.PATH??""}`,...extra})});
 running.push(proc);
 let out="";
 void (async()=>{for await(const chunk of proc.stdout)out+=Buffer.from(chunk).toString();})();
 void (async()=>{for await(const chunk of proc.stderr)out+=Buffer.from(chunk).toString();})();
 return {proc,out:()=>out};
};
export const stopShim=async(shim:{proc:Bun.Subprocess<"ignore","pipe","pipe">}):Promise<number|null>=>{shim.proc.kill("SIGTERM");const code=await Promise.race([shim.proc.exited,Bun.sleep(15_000).then(()=>"hung" as const)]);if(code==="hung"){shim.proc.kill("SIGKILL");throw Error("the shim did not stop");}return code;};
export const ranOf=(box:Sandbox):string=>existsSync(join(box.repo,"ran.txt"))?readFileSync(join(box.repo,"ran.txt"),"utf8"):"";
export const phaseOf=(box:Sandbox):string|undefined=>readEntryStateV1(box.entry)?.phase;

export const reporting=(digest:string|null,counter:string,body="#"):string=>`#!/bin/sh\necho x >> "${counter}"\nif [ "$1 $2" = "replica self-check" ]; then echo '{"ok":true,"digest":${digest===null?"null":`"${digest}"`}}'; exit 0; fi\n${body}\n`;
/** 🔌️ The install port of the logic tests: runs the install of the boot program of the module in this process, with the self-test port answering success, so no child process and no self-test spawn is paid; the one smoke test uses the real spawner. */
export const inProcessInstallV1:EntryInstallPortV1=async request=>{
 const argument=(name:string):string|undefined=>{const index=request.args.indexOf(`--${name}`);return index<0?undefined:request.args[index+1];};
 const program=request.args[0]!,worktree=resolve(argument("worktree")!),store=argument("store")??null;
 const {installV1}=await import(program) as {installV1:(options:object)=>Promise<unknown>};
 const result=await installV1({entry:entryDirectoryV1(request.environment as NodeJS.ProcessEnv),worktree,store,moduleRel:argument("module"),from:dirname(program),environment:request.environment,selfTest:async()=>undefined});
 return {out:`${JSON.stringify(result)}\n`,err:""};
};
