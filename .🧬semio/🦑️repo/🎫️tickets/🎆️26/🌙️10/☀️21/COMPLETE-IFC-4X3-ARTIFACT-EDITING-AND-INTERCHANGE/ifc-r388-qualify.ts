/** 🧾 Produces source-bound native and browser evidence for the next IFC release. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve,sep} from "node:path";
import {distinctSolidUpdates} from "./ifc-r388-distinct-solid.ts";
import {parseFileEvidence} from "./ifc-file-evidence-parser.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import ts from "typescript";

const root=import.meta.dirname,work=resolve(".");
export const candidate=resolve(root,"🗑️generated/r388-auth");
export const pin="c243b1ebf85ef35460cbaa48379e7d43a394fd921e4a045ccb62053b0918f9c7";
export const prior="5779bac266746a3afa544128662346917a5983f76c2c77f51404e247624ba185";
export const sourcePin="223647ec5c6e87b9044796e8971f9389692b0512c4a44838ce1c794328eda3bc";
export const slices=[
 {engine:"native",files:["ifc-distinct-solid-preview.test.ts"],preloads:["ifc-r388-distinct-solid-binding.ts"]},
 {engine:"chromium",files:["ifc-distinct-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"],preloads:[]},
 {engine:"webkit",files:["ifc-distinct-solid-preview-browser.test.ts"],preloads:[]},
] as const;
const key=(path:string)=>relative(work,path).split(sep).join("/");
const hash=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");

async function inputs(paths:string[]){
 const pending=[...paths],files=new Map<string,string>();
 while(pending.length){
  const path=pending.pop()!;
  assert.ok(path.startsWith(work+sep),path);
  if(files.has(path))continue;
  const bytes=await Bun.file(path).bytes();
  files.set(path,hash(bytes));
  if(!/[.](?:ts|mjs|js)$/u.test(path))continue;
  for(const entry of ts.preProcessFile(new TextDecoder().decode(bytes),true,true).importedFiles){
   if(!entry.fileName.startsWith("."))continue;
   const base=resolve(dirname(path),entry.fileName);
   const options=[base,base+".ts",base+".json",base+".mjs",resolve(base,"index.ts")];
   let found:string|undefined;
   for(const option of options){if(await Bun.file(option).exists()){found=option;break;}}
   assert.ok(found,path+" "+entry.fileName);
   pending.push(found);
  }
 }
 return [...files].sort(([a],[b])=>a<b?-1:a>b?1:0).map(([path,digest])=>[key(path),digest]);
}

/** 🔏 Pins the test runner, source postimages, fixture dependencies and execution matrix. */
export async function fingerprint(updates?:ReadonlyMap<string,string>){
 updates??=await distinctSolidUpdates();
 const plan=await Bun.file(resolve(root,"🗑️generated/ifc-standalone-r388-plan.json")).text();
 assert.equal(hash(plan),sourcePin);
 assert.equal((await readPinnedStandaloneIfcSite(candidate,pin)).size,10);
 return hash(JSON.stringify({
  pin,prior,sourcePin,slices,updates:[...updates].map(([path,text])=>[key(path),hash(text)]),
  files:await inputs([import.meta.path,...new Set(slices.flatMap(row=>[...row.files,...row.preloads]).map(name=>resolve(root,name)))]),
 }));
}

if(import.meta.main){
 const [mode,expected]=Bun.argv.slice(2);
 assert.ok(mode==="--fingerprint"||mode==="--qualify");
 const registry=await fingerprint();
 if(mode==="--fingerprint"){console.log(JSON.stringify({registry,sourcePin,pin}));process.exit(0);}
 assert.equal(registry,expected);
 await readPinnedStandaloneIfcSite(resolve("../ifc.semio-tech.com"),prior);
 const results=[];
 for(const row of slices){
  const paths=row.files.map(file=>resolve(root,file));
  const run=Bun.spawn(["bun","test",...row.preloads.flatMap(file=>["--preload",resolve(root,file)]),...paths],{
   env:{...process.env,IFC_POC_TEST_DIR:candidate,IFC_POC_TEST_MANIFEST:pin,IFC_DISTINCT_ENGINE:row.engine},
   stdout:"pipe",stderr:"pipe",
  });
  const [out,err,exit]=await Promise.all([new Response(run.stdout).text(),new Response(run.stderr).text(),run.exited]);
  const output=out+"\n"+err;process.stdout.write(output);
  assert.equal(exit,0);
  const proof=parseFileEvidence(output,paths.map(path=>key(path)+":"));
  const result={engine:row.engine,files:row.files.length,cases:proof.pass,assertions:proof.assertions};
  assert.equal(await fingerprint(),registry);
  results.push(result);
  console.log(JSON.stringify({result,registry,pin}));
 }
 console.log(JSON.stringify({qualified:results,registry,pin,sourcePin}));
}
