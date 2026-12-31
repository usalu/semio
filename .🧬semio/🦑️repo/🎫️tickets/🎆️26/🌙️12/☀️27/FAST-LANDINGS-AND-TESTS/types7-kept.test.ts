import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {copyFileSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,statSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {keptCompile,parts,prune} from "./types7-kept.ts";
import cases from "./types-kept-cases.json" with {type:"json"};

/** 🧪️ The cut of the list and the store by themselves, then the candidate `stage-types-7.ts.new` beside the present `stage-types-7.ts` on a tiny invented live tree and stage: the present script, which starts every call empty, says what is right. */
const box=realpathSync(mkdtempSync(join(tmpdir(),"types7-kept-")));
afterAll(()=>rmSync(box,{recursive:true,force:true}));
const write=(path:string,text:string):void=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
const list=Array.from({length:400},(_,at)=>`module-${String(at).padStart(3,"0")}/file.ts`);

test("a cut holds every file once, within its bounds, and a new or a removed file changes few parts",()=>{
 const cut=parts(list,48),held=cut.flatMap(part=>part.files);
 expect(held).toEqual(list);
 expect(cut.every((part,at)=>part.files.length<=48&&(at===cut.length-1||part.files.length>=24))).toBe(true);
 expect(new Set(cut.map(part=>part.name)).size).toBe(cut.length);
 const whole=new Set(cut.map(part=>part.files.join()));
 for(const changed of [[...list.slice(0,100),"module-099/new.ts",...list.slice(100)],list.filter((_,at)=>at!==100)])
  expect(parts(changed,48).filter(part=>!whole.has(part.files.join())).length).toBeLessThanOrEqual(3);
 expect(parts(list.slice(0,9),48).map(part=>part.name)).toEqual(["end"]);
});

test("a call starts from its own record, else from the newest of its side and project, keeps what it wrote and leaves only its own list",async()=>{
 const store=join(box,"store"),folder=join(store,"work-1"),record=join(folder,"library-0a.tsbuildinfo"),configuration=join(folder,"library-0a.json"),seen:(string|undefined)[]=[];
 write(configuration,JSON.stringify({compilerOptions:{tsBuildInfoFile:record}}));
 const call=(side:string,name:string,text:string|undefined,status:number|null=0)=>keptCompile(store,side,name,{configuration},async request=>{
  if(!request.includeProgram)return {status:0,output:""};
  seen.push(existsSync(record)?readFileSync(record,"utf8"):undefined);
  if(text!==undefined)writeFileSync(record,text);
  return {status,output:"",files:["/a.ts"]};
 });
 await call("live","one","first");
 expect(readFileSync(record,"utf8")).toBe(JSON.stringify({fileNames:["/a.ts"]}));
 rmSync(record);await call("live","two","second");
 rmSync(record);await call("live","one",undefined);
 rmSync(record);await call("stage","one","other");
 rmSync(record);await call("live","one","cut off",null);
 rmSync(record,{force:true});await call("live","one",undefined);
 expect(seen).toEqual([undefined,"first","first",undefined,"first","first"]);
});

test("the store keeps the newest records within its bytes",()=>{
 const store=join(box,"pruned");
 for(const [at,name] of ["old","middle","new"].entries()){write(join(store,"kept",name),"x".repeat(100));utimesSync(join(store,"kept",name),at+1,at+1);}
 expect(prune(store,250)).toBe(200);
 expect(readdirSync(join(store,"kept")).sort()).toEqual(["middle","new"]);
});

const real=join(homedir(),"Documents/semio"),here=import.meta.dir,small=join(here,"../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS"),tool=join(homedir(),".local/share/semio/bounded-mirrors/types7-tool");
const live=join(box,"live"),mirror=join(box,"mirror"),scripts=join(box,"scripts");
const tree:Record<string,string>={
 "tsconfig.json":JSON.stringify({compilerOptions:{strict:true,target:"ESNext",module:"ESNext",moduleResolution:"bundler",types:[],noEmit:true,allowImportingTsExtensions:true}}),
 "base.ts":"export const value=1;\n",
 "use.ts":'import {value} from "./base";\nexport const n:number=value;\n',
 "old.ts":'export const old:number="old";\n',
};
for(const root of [live,mirror]){
 for(const [path,text] of Object.entries(tree))write(join(root,path),text);
 mkdirSync(join(root,"node_modules"),{recursive:true});symlinkSync(join(real,"node_modules/@typescript"),join(root,"node_modules/@typescript"));
}
for(const [from,to] of [[join(small,"stage-types-7.ts"),"small/present.ts"],[join(small,"stage-types-7.ts.new"),"small/candidate.ts"],[join(small,"types7-loaded.ts"),"small/types7-loaded.ts"],[join(here,"types7-kept.ts"),"FAST-LANDINGS-AND-TESTS/types7-kept.ts"]] as const){mkdirSync(dirname(join(scripts,to)),{recursive:true});copyFileSync(from,join(scripts,to));}
write(join(box,"list"),"base.ts\nold.ts\nuse.ts\n");
const run=(script:string,keep:string):Readonly<{status:number|null;rows:readonly string[]}>=>{
 const ran=spawnSync(process.execPath,[join(scripts,"small",script),tool,mirror,join(box,"list"),"48"],{cwd:live,encoding:"utf8",env:{...process.env,TYPES7_KEEP:undefined,TYPES7_CHANGED:"base.ts",...keep===""?{}:{TYPES7_KEEP:keep},TYPES7_STATE:join(box,"state")}});
 return {status:ran.status,rows:ran.stdout.split("\n").filter(row=>/^(NEW|ALSO|VERDICT|LOADED|NO VERDICT|THE CHECK)/u.test(row)).map(row=>row.replace(/^LOADED \d+ files/u,"LOADED").replace(/\d+ the compiler's own, /u,""))};
};

test("the candidate says what the present script says: first run, again, after a change of the stage and after the change is taken back",()=>{
 for(const [text,status] of [["export const value=1;\n",0],["export const value=1;\n",0],['export const value="text";\n',1],["export const value=2;\n",0]] as const){
  write(join(mirror,"base.ts"),text);
  const present=run("present.ts",""),kept=run("candidate.ts","yes");
  expect(run("candidate.ts","")).toEqual(present);
  expect(present.status).toBe(status);
  expect(kept).toEqual(present);
  expect(kept.rows.at(-1)).toContain("0 of them live's (packages not counted), 0 of these changed by the stage, 0 seen twice");
  expect(kept.rows.at(-1)).toContain("0 not found");
 }
 expect(readdirSync(join(box,"state/kept")).filter(entry=>!entry.endsWith(".globals")).length).toBe(2);
 expect(readdirSync(join(box,"state")).filter(entry=>entry.startsWith("work-"))).toEqual([]);
},600_000);

test("the candidate still refuses a verdict when the compiler read live's text of a changed file",()=>{
 write(join(mirror,"use.ts"),`import {value} from "${join(live,"base")}";\nexport const n:number=value;\n`);
 const kept=run("candidate.ts","yes");
 expect(kept.status).toBe(2);
 expect(kept.rows.at(-1)).toContain("NO VERDICT");
},600_000);

type Step=Readonly<{set?:Record<string,string|null>;roots?:string[];options?:Record<string,unknown>;keep_time?:boolean;cut_record?:boolean;expect:string[]}>;
const native=join(real,`node_modules/@typescript/typescript-${process.platform}-${process.arch}/lib/tsc`);

test("through keptCompile every case of types-kept-cases.json says what a fresh call says, also those a kept record alone gets wrong",async()=>{
 for(const held of cases.cases as unknown as readonly Readonly<{name:string;files:Record<string,string>;roots:string[]|null;options?:Record<string,unknown>;steps:readonly Step[]}>[]){
  const root=realpathSync(mkdtempSync(join(box,"case-"))),store=join(root,".store"),folder=join(store,"work-1"),record=join(folder,"library-0a.tsbuildinfo"),configuration=join(folder,"library-0a.json"),fresh=join(folder,"fresh.tsbuildinfo");
  for(const [path,text] of Object.entries(held.files))write(join(root,path),text);
  let roots=held.roots??Object.keys(held.files).sort(),options={...held.options};
  const rows:string[][]=[];
  const run=async(request:{configuration:string;listOnly?:boolean;includeProgram?:boolean},at:string=record)=>{
   const ran=spawnSync(native,["-p",request.configuration,"--tsBuildInfoFile",at,request.listOnly?"--listFilesOnly":"--listFiles"],{cwd:root,encoding:"utf8"}),lines=ran.stdout.split("\n");
   if(!request.listOnly)rows.push(lines.filter(line=>/error TS\d+:/u.test(line)||line.startsWith(" ")).map(line=>line.replaceAll(root+"/","")));
   return {status:ran.status,output:ran.stdout,files:lines.filter(line=>line.startsWith("/"))};
  };
  const call=async()=>{
   write(configuration,JSON.stringify({compilerOptions:{noEmit:true,incremental:true,tsBuildInfoFile:record,strict:true,target:"ESNext",module:"ESNext",moduleResolution:"bundler",types:[],pretty:false,...options},include:[],files:roots.map(file=>join(root,file))}));
   await keptCompile(store,"live","one",{configuration},run);
   rmSync(fresh,{force:true});await run({configuration},fresh);
   const [kept,empty]=rows.splice(-2) as [string[],string[]];
   expect([held.name,kept]).toEqual([held.name,empty]);
  };
  await call();
  for(const step of held.steps){
   for(const [path,text] of Object.entries(step.set??{})){
    const target=join(root,path);
    if(text===null){rmSync(target);continue;}
    const before=step.keep_time?statSync(target):undefined;write(target,text);
    if(before)utimesSync(target,before.atime,before.mtime);
   }
   roots=step.roots??[...new Set([...roots,...held.roots?[]:Object.keys(step.set??{}).filter(path=>!path.includes("node_modules"))])].filter(file=>existsSync(join(root,file))).sort();
   options={...options,...step.options};
   const at=join(store,"kept/live.library.one");
   if(step.cut_record){const text=readFileSync(at,"utf8");writeFileSync(at,text.slice(0,text.length/2));}
   await call();
  }
 }
},600_000);
