/** 🧠️ A captured module names itself in its module meta, and its JSX runtime comes only from the admitted snapshot. */
import{capturedLoaderPrefixV1}from"../../🍞️bun/🚚️launch/🟨️.mjs";
import{test,expect}from"bun:test";
import{createHash}from"node:crypto";
import{closeSync as closeFileV1,mkdirSync as makeDirectoryV1,mkdtempSync as makeTemporaryV1,openSync as openFileV1,realpathSync as realPathV1,rmSync as removeTreeV1,writeFileSync as writeFileSyncV1}from"node:fs";
import{spawnSync as spawnSyncV1}from"node:child_process";
import{tmpdir as temporaryDirectoryV1}from"node:os";
import{dirname,join}from"node:path";
import{closureLiteralSitesV1}from"../../../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts";
import{fileURLToPath as fileURLToPathV1}from"node:url";
import{buildSourceClosureStreamLoaderV1}from"../../🟦️.ts";
import fixture from"./🔣️.json";
import{manifestOfFilesV1}from"../🗃️contents/🟦️.ts";
import pinned from"./📌️pinned-reader.json";

const environmentV1={...process.env,BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"};

/** 🧱️ The snapshot text of a file tree rooted at `root`: rows sorted as the capture writes them, every relative import mapped to its own path. */
function snapshotOfV1(area:string,root:string,files:Readonly<Record<string,string>>,declared:Readonly<Record<string,Record<string,string>>>={}){
 return manifestOfFilesV1(area,root,"entry.ts",files,(path,body)=>{
  const imports=Object.fromEntries([...body.matchAll(/from"\.\/([^"]+)"/gu)].map(match=>["./"+match[1]!,match[1]!]));
  if(/\.[jt]sx$/u.test(path)&&closureLiteralSitesV1(path,body).some(({specifier})=>specifier==="react/jsx-dev-runtime"))imports["react/jsx-dev-runtime"]="runtime.js";
  return {...imports,...declared[path]};
 });
}

/** 🏃️ Runs the tree under the aux loader, the snapshot an inherited file descriptor 3 as the command publishes it. */
function runLoadedV1(area:string,files:Readonly<Record<string,string>>,declared:Readonly<Record<string,Record<string,string>>>={}):{status:number|null;out:string;err:string}{
 const root=join(area,"loaded"),{text,sha256,environment}=snapshotOfV1(area,root,files,declared),file=join(area,"snapshot.json");writeFileSyncV1(file,text);const descriptor=openFileV1(file,"r");
 try{const run=spawnSyncV1(process.execPath,[...capturedLoaderPrefixV1(buildSourceClosureStreamLoaderV1),sha256],{encoding:"utf8",env:{...environmentV1,...environment},stdio:["ignore","pipe","pipe",descriptor]});return{status:run.status,out:run.stdout,err:run.stderr};}finally{closeFileV1(descriptor);}
}

/** 🌍️ Runs the same tree natively from disk by Bun's own module loader, the independent implementation the loader is checked against. */
function runNativeV1(area:string,files:Readonly<Record<string,string>>):{status:number|null;out:string;err:string}{
 const root=join(area,"native");for(const[path,body]of Object.entries(files)){makeDirectoryV1(dirname(join(root,path)),{recursive:true});writeFileSyncV1(join(root,path),body);}
 const run=spawnSyncV1(process.execPath,["--eval",`const module=await import(${JSON.stringify(join(root,"entry.ts"))});await module.runCapturedBuildSourceV1();`],{encoding:"utf8",env:environmentV1});return{status:run.status,out:run.stdout,err:run.stderr};
}

const filesOfV1=(files:Readonly<Record<string,string|undefined>>):Record<string,string>=>Object.fromEntries(Object.entries(files).filter((entry):entry is[string,string]=>typeof entry[1]==="string"));
const expandV1=(value:unknown,root:string):unknown=>typeof value==="string"?value.replaceAll("{root}",root):Array.isArray(value)?value.map(item=>expandV1(item,root)):value&&typeof value==="object"?Object.fromEntries(Object.entries(value).map(([key,item])=>[key,expandV1(item,root)])):value;

test("module meta of a captured module names that module and equals Bun's native loader and the fixture",()=>{
 const area=realPathV1(makeTemporaryV1(join(temporaryDirectoryV1(),"mm-")));
 try{
  for(const row of fixture.cases){
   const files=filesOfV1(row.files),loaded=runLoadedV1(area,files),native=runNativeV1(area,files);
   expect(loaded.err).toBe("");expect(native.err).toBe("");expect(loaded.status).toBe(0);expect(native.status).toBe(0);
   const got=JSON.parse(loaded.out),reference=JSON.parse(native.out.split(join(area,"native")).join(join(area,"loaded")));
   expect(got).toEqual(expandV1(row.expected,join(area,"loaded")));expect(got).toEqual(reference);
  }
 }finally{removeTreeV1(area,{recursive:true,force:true});}
},60000);

/** 📏️ A tree of `count` modules, each a few kilobytes that use their own module meta, under one entry that reports the resident set of the process after loading them all. */
function crowdV1(count:number):Record<string,string>{
 const body=(index:number)=>`export const v${index}=import.meta.url.length+${index};\n`+Array.from({length:60},(_,k)=>`export function g${index}_${k}(a:number){return a*${k}+"${"x".repeat(40)}${k}".length;}`).join("\n"),files:Record<string,string>={};
 for(let index=0;index<count;index++)files[`m${index}.ts`]=body(index);
 files["entry.ts"]=Array.from({length:count},(_,index)=>`import{v${index}}from"./m${index}.ts";`).join("")+`export async function runCapturedBuildSourceV1(){let s=0;${Array.from({length:count},(_,index)=>`s+=v${index};`).join("")}console.log(JSON.stringify({sum:s,rssMegabytes:process.memoryUsage().rss/1048576}));}`;
 return files;
}

test("a captured crowd of modules shares its transpilers: loading 600 modules stays far below the one-transpiler-per-module footprint",()=>{
 const area=realPathV1(makeTemporaryV1(join(temporaryDirectoryV1(),"mm-")));
 try{
  const small=runLoadedV1(area,crowdV1(50)),large=runLoadedV1(area,crowdV1(600));
  expect(small.err).toBe("");expect(large.err).toBe("");expect(large.status).toBe(0);
  const grown=JSON.parse(large.out).rssMegabytes-JSON.parse(small.out).rssMegabytes;
  expect(grown).toBeLessThan(65);
 }finally{removeTreeV1(area,{recursive:true,force:true});}
},120000);

test("the pinned image reader of a captured command answers the admitted bytes however the live tree is edited during the command",()=>{
 const area=realPathV1(makeTemporaryV1(join(temporaryDirectoryV1(),"pr-")));
 try{
  const entry=`import{mkdirSync,writeFileSync}from"node:fs";export async function runCapturedBuildSourceV1(){const read=import.meta.semioCapturedPhysicalSourceReader,path=import.meta.dir+"/data.json",answers=[];for(const edit of ${JSON.stringify(pinned.edits)}){mkdirSync(import.meta.dir,{recursive:true});writeFileSync(path,edit);answers.push(read(path)?.toString("utf8")??null);}console.log(JSON.stringify({answers,unadmitted:read(import.meta.dir+"/"+${JSON.stringify(pinned.unadmitted)})??null,typeofReader:typeof read}));}`;
  const run=runLoadedV1(area,{...pinned.files,"entry.ts":entry});
  expect(run.err).toBe("");expect(run.status).toBe(0);
  expect(JSON.parse(run.out)).toEqual({answers:pinned.edits.map(()=>pinned.files["data.json"]),unadmitted:null,typeofReader:"function"});
 }finally{removeTreeV1(area,{recursive:true,force:true});}
},60000);


test("a captured module can read its own top-level source image",()=>{
 const area=realPathV1(makeTemporaryV1(join(temporaryDirectoryV1(),"self-image-")));
 try{
  const child=`import{fileURLToPath}from"node:url";const own=fileURLToPath(import.meta.url),sources=import.meta.semioCapturedPhysicalSources,read=import.meta.semioCapturedPhysicalSourceReader;export const observed={admitted:sources.sources.some(row=>sources.root+"/"+row.path===own),reader:typeof read,source:read?.(own)?.toString("utf8")??null};`,entry=`import{observed}from"./self.mjs";export async function runCapturedBuildSourceV1(){console.log(JSON.stringify(observed));}`;
  const run=runLoadedV1(area,{"entry.ts":entry,"self.mjs":child});expect(run.err).toBe("");expect(run.status).toBe(0);expect(JSON.parse(run.out)).toEqual({admitted:true,reader:"function",source:child});
 }finally{removeTreeV1(area,{recursive:true,force:true});}
},60000);


test("the native wrapper bundle uses the same JSX and TSX source dialects as the direct runtime",()=>{
 const row=fixture.cases.find(item=>item.name==="jsx-and-tsx-retain-source-dialect")!;
 const area=realPathV1(makeTemporaryV1(join(temporaryDirectoryV1(),"jsx-")));
 try{
  const files=filesOfV1(row.files);
  for(const[name,body]of Object.entries(files)){const path=join(area,name);makeDirectoryV1(dirname(path),{recursive:true});writeFileSyncV1(path,body);}
  const entry=join(area,"bundle-entry.ts");
  writeFileSyncV1(entry,'import{runCapturedBuildSourceV1}from"./entry.ts";await runCapturedBuildSourceV1();');
  const producer=new URL("../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🏗️native-bundle/📜️script.ts",import.meta.url);
  const bundle=spawnSyncV1(process.execPath,[fileURLToPathV1(producer),entry],{encoding:"utf8",env:environmentV1});
  expect(bundle.stderr).toBe("");expect(bundle.status).toBe(0);
  const output=join(area,"bundle.mjs");writeFileSyncV1(output,bundle.stdout);
  const run=spawnSyncV1(process.execPath,[output],{encoding:"utf8",env:environmentV1});
  expect(run.stderr).toBe("");expect(run.status).toBe(0);
  expect(JSON.parse(run.stdout)).toEqual(row.expected);
  expect(JSON.parse(runNativeV1(area,files).out)).toEqual(row.expected);
 }finally{removeTreeV1(area,{recursive:true,force:true});}
},60000);

/** 🫙️ The stub runtime stands in for React, so no package installation takes part; a snapshot that does not map the runtime edge must not reach the live tree for it. */
test("a captured module whose JSX runtime edge is not admitted is refused",()=>{
 const row=fixture.cases.find(item=>item.name==="jsx-and-tsx-retain-source-dialect")!,area=realPathV1(makeTemporaryV1(join(temporaryDirectoryV1(),"jsxr-")));
 try{
  const root=join(area,"loaded"),{text,sha256,environment}=manifestOfFilesV1(area,root,"entry.ts",filesOfV1(row.files),(_path,body)=>Object.fromEntries([...body.matchAll(/from"\.\/([^"]+)"/gu)].map(match=>["./"+match[1]!,match[1]!]))),file=join(area,"snapshot.json");writeFileSyncV1(file,text);const descriptor=openFileV1(file,"r");
  let run;try{run=spawnSyncV1(process.execPath,[...capturedLoaderPrefixV1(buildSourceClosureStreamLoaderV1),sha256],{encoding:"utf8",env:{...environmentV1,...environment},stdio:["ignore","pipe","pipe",descriptor]});}finally{closeFileV1(descriptor);}
  expect(run.status).not.toBe(0);expect(run.stderr).toContain("react/jsx-dev-runtime");
 }finally{removeTreeV1(area,{recursive:true,force:true});}
},60000);

/** 🔂️ The loader resolves relative imports itself and never hands them to the built-in rewrite: a source whose quoted text and backtick pattern send that rewrite to its token reader is refused with "9 built-in imports and the rewrite identified 1" when its eight relative imports are counted with its one built-in import. */
test("relative imports beside a built-in import are not counted as built-in imports",()=>{
 const names=Array.from({length:8},(_,index)=>"m"+index),area=realPathV1(makeTemporaryV1(join(temporaryDirectoryV1(),"nine-")));
 try{
  const files:Record<string,string>={"entry.ts":'import{readFileSync}from"node:fs";const tick=/\x60/;const said=\'from "node:fs"\';export async function runCapturedBuildSourceV1(){const all=await Promise.all(['+names.map(name=>`import("./${name}.ts")`).join(",")+']);console.log(JSON.stringify({sum:all.reduce((total,module)=>total+module.v,0),reader:typeof readFileSync,quoted:said.length,tick:tick.source.length}));}'};
  for(const[index,name]of names.entries())files[name+".ts"]=`export const v=${index};`;
  const loaded=runLoadedV1(area,files,{"entry.ts":Object.fromEntries(names.map(name=>["./"+name+".ts",name+".ts"]))}),native=runNativeV1(area,files);
  expect(loaded.err).toBe("");expect(native.err).toBe("");expect(JSON.parse(loaded.out)).toEqual(JSON.parse(native.out));expect(JSON.parse(loaded.out).sum).toBe(28);
 }finally{removeTreeV1(area,{recursive:true,force:true});}
},60000);
