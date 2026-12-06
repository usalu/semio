import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {landBuildOverlayV1,landCloneTreeV1,landOverlayMarkerV1,landSpawnWaitV1,landUpdateTreeV1} from "../../🪟️overlay/🟦️.ts";
import {readLandPolicyV1} from "../../🟦️.ts";

const oracle=join(import.meta.dir,"🐍️tree-digest.py");
const digest=(folder:string):string=>spawnSync("python3",["-I",oracle,folder],{encoding:"utf8"}).stdout.trim();
const put=(root:string,path:string,text:string,time?:number):void=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);if(time!==undefined)utimesSync(join(root,path),time,time);};
const scratch=(body:(directory:string)=>Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"land-update-"));try{await body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};

test("an updated clone equals a fresh clone of the changed live tree (python digest) and re-clones only what differs",scratch(async directory=>{
 const live=join(directory,"live"),clone=join(directory,"clone"),fresh=join(directory,"fresh");
 put(live,"a/one.ts","export const one=1;\n",1000);put(live,"a/b/two.ts","export const two=2;\n",1000);put(live,"c/three.ts","3\n",1000);put(live,"c/gone.ts","x\n",1000);
 symlinkSync("a/one.ts",join(live,"link"));
 await landCloneTreeV1(live,clone);
 put(live,"a/one.ts","export const one=10;\n",2000);put(live,"a/b/new.ts","new\n",2000);rmSync(join(live,"c/gone.ts"));rmSync(join(live,"link"));symlinkSync("c/three.ts",join(live,"link"));
 put(clone,"c/extra.ts","stale\n");
 const inode=(path:string)=>lstatSync(path).ino;
 const untouched=inode(join(clone,"a/b/two.ts")),touched=inode(join(clone,"a/one.ts"));
 await landUpdateTreeV1(live,clone);
 await landCloneTreeV1(live,fresh);
 expect(digest(clone)).toBe(digest(fresh));
 expect(JSON.parse(digest(clone)).length).toBeGreaterThan(5);
 expect(inode(join(clone,"a/b/two.ts"))).toBe(untouched);
 expect(inode(join(clone,"a/one.ts"))).not.toBe(touched);
 expect(existsSync(join(clone,"c/extra.ts"))).toBe(false);
 expect(readFileSync(join(clone,"a/one.ts"),"utf8")).toBe("export const one=10;\n");
}));

test("a second update of an unchanged tree writes nothing: every inode stays",scratch(async directory=>{
 const live=join(directory,"live"),clone=join(directory,"clone");
 for(let index=0;index<20;index++)put(live,`d${index%4}/f${index}.ts`,`${index}\n`,1000);
 await landCloneTreeV1(live,clone);
 const before=digest(clone),inodes=Array.from({length:20},(_,index)=>lstatSync(join(clone,`d${index%4}/f${index}.ts`)).ino);
 await landUpdateTreeV1(live,clone);
 expect(digest(clone)).toBe(before);
 expect(Array.from({length:20},(_,index)=>lstatSync(join(clone,`d${index%4}/f${index}.ts`)).ino)).toEqual(inodes);
}));

test("a missing clone is cloned whole and a cancelled update refuses",scratch(async directory=>{
 const live=join(directory,"live"),clone=join(directory,"clone");put(live,"x/y.ts","1\n");
 await landUpdateTreeV1(live,clone);
 expect(digest(clone)).toBe(digest(live));
 const stop=new AbortController();stop.abort();
 await expect(landUpdateTreeV1(live,clone,stop.signal)).rejects.toThrow();
}));

test("the portable clone fallback preserves the source tree and respects a pre-cancelled clone",scratch(async directory=>{
 const live=join(directory,"source"),copy=join(directory,"copy");
 put(live,"a/one.ts","one");put(live,"two.ts","two");
 symlinkSync("a/one.ts",join(live,"link"));
 await landCloneTreeV1(live,copy,undefined,"win32");
 expect(digest(copy)).toBe(digest(live));
 put(copy,"unchanged.ts","keep");
 const abort=new AbortController(),reason=Error("cancel clone before replacing");
 abort.abort(reason);
 await expect(landCloneTreeV1(live,copy,abort.signal,"win32")).rejects.toBe(reason);
 expect(readFileSync(join(copy,"unchanged.ts"),"utf8")).toBe("keep");
}));

test("aborting an owned clone process waits until it is no longer alive",scratch(async directory=>{
 const ready=join(directory,"ready"),abort=new AbortController();
 const signal=AbortSignal.any([abort.signal,AbortSignal.timeout(3000)]);
 const code='const {writeFileSync}=require("node:fs");process.on("SIGTERM",()=>setTimeout(()=>process.exit(0),100));writeFileSync(process.argv[1],String(process.pid));setTimeout(()=>{},2500);';
 const terminal=landSpawnWaitV1(process.execPath,["-e",code,ready],{signal}).then(()=>null,error=>error);
 for(let poll=0;poll<100&&!existsSync(ready);poll++)await new Promise(resolve=>setTimeout(resolve,10));
 const pid=Number(readFileSync(ready,"utf8"));
 abort.abort();
 expect(await terminal).toBeInstanceOf(Error);
 expect(()=>process.kill(pid,0)).toThrow();
}));

const markerOracle=join(import.meta.dir,"🐍️overlay-marker.py"),markerFixture=join(import.meta.dir,"🔣️overlay-marker.json");

test("a build that dies keeps a warm overlay warm and leaves a cold one cold, and the next build converges (fixture and python oracle)",scratch(async directory=>{
 const cases=(await Bun.file(markerFixture).json()).cases as readonly Readonly<{events:readonly string[];rows:readonly Readonly<{mode:string;marker:boolean}>[]}>[];
 expect(JSON.parse(spawnSync("python3",["-I",markerOracle,markerFixture],{encoding:"utf8",maxBuffer:1<<26}).stdout)).toEqual(cases);
 const live=join(directory,"live"),base=join(directory,"base"),limits=readLandPolicyV1(),policy={...limits,overlay:{...limits.overlay,retain:true,roots:["lib"],rustRoots:[],rootFiles:[],links:[],inputs:[],mirrors:{}}} as unknown as typeof limits;
 put(live,"lib/b/c.ts","c\n",1000);
 for(const [index,row] of cases.entries()){
  const overlay=join(base,"lane"+index),seen:{mode:string;marker:boolean}[]=[];
  for(const [step,event] of row.events.entries()){
   const modes:string[]=[],text=`a${index}${step}\n`;
   put(live,"lib/a.ts",text,2000+index*10+step);
   const ports={
    update:async(source:string,target:string,signal?:AbortSignal)=>{modes.push("warm");if(event==="die")throw new Error("died");await landUpdateTreeV1(source,target,signal);},
    clone:async(source:string,target:string,signal?:AbortSignal)=>{modes.push("cold");if(event==="die")throw new Error("died");await landCloneTreeV1(source,target,signal);},
   };
   await landBuildOverlayV1(live,overlay,{entries:[],bytes:new Map()} as never,ports,policy).then(()=>undefined,()=>undefined);
   seen.push({mode:modes[0]!,marker:existsSync(join(overlay,landOverlayMarkerV1))});
   if(event==="ok")expect(readFileSync(join(overlay,"lib/a.ts"),"utf8")).toBe(text);
  }
  expect(seen,row.events.join()).toEqual(row.rows as never);
 }
}));
