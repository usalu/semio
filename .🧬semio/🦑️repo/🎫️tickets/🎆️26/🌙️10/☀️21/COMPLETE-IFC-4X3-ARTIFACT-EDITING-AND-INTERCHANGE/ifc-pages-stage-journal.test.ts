/** 🧪 Exercises interrupted Pages publication against authenticated standalone assets. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import cases from "./ifc-pages-stage-journal-cases.json";
import schema from "./ifc-pages-stage-journal-cases.schema.json";
import {createHash} from "node:crypto";
import {cp,mkdir,mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {preparePagesJournal,resumePagesJournal} from "./ifc-pages-stage-journal.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const generated=resolve(import.meta.dirname,"🗑️generated"),prior=resolve(generated,"r369-auth"),next=resolve(generated,"r370-auth");
const priorPin="8b3ae78d4953dd5db45c30b3dbb63dde03b94cb3a89ca131b907ed0b4b7890d8";
const nextPin="8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a";
const [partial,switched]=cases.recoveries;
const phasePin=(name:string)=>name==="prior"?priorPin:nextPin;
const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
async function virtual(test:(scope:Awaited<ReturnType<typeof preparePagesJournal>>)=>Promise<void>){
 const base=await mkdtemp(join(generated,"stage-journal-"));
 try{
  const checkout=join(base,"pages");
  await cp(prior,checkout,{recursive:true});
  await mkdir(join(checkout,".git"));
  await writeFile(join(checkout,"README.md"),"user-owned");
  await test(await preparePagesJournal({checkout,candidate:next,journal:join(base,"recovery"),priorPin,nextPin}));
 }finally{await rm(base,{recursive:true,force:true});}
}

test("a fresh owner resumes a partially replaced site and preserves user files",()=>virtual(async scope=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const {checkout}=scope;
 await expect(resumePagesJournal(scope,nextPin,({phase})=>{
  if(phase===partial!.phase)throw Error("test stopped mid-publication");
 })).rejects.toThrow("test stopped");
 expect(digest(await readFile(join(checkout,".ifc-poc.json")))).toBe(phasePin(partial!.manifestAfterStop));
 for(const entry of ["index.html","app.js","loader.js","offline.js"])expect((await readFile(join(checkout,entry))).length).toBeGreaterThan(0);
 expect((await resumePagesJournal({...scope},phasePin(partial!.resume))).pin).toBe(nextPin);
 expect((await readPinnedStandaloneIfcSite(checkout,nextPin)).size).toBe(10);
 expect(await readFile(join(checkout,"README.md"),"utf8")).toBe("user-owned");
 expect((await resumePagesJournal({...scope},nextPin)).changed).toBe(0);
}));

test("the old site can be restored after the manifest switch and before cleanup",()=>virtual(async scope=>{
 await expect(resumePagesJournal(scope,nextPin,({phase})=>{
  if(phase===switched!.phase)throw Error("test stopped after manifest");
 })).rejects.toThrow("test stopped");
 expect(digest(await readFile(join(scope.checkout,".ifc-poc.json")))).toBe(phasePin(switched!.manifestAfterStop));
 expect((await resumePagesJournal(scope,phasePin(switched!.resume))).pin).toBe(priorPin);
 expect((await readPinnedStandaloneIfcSite(scope.checkout,priorPin)).size).toBe(10);
}));

test("unowned live bytes or changed journal metadata stop all writes",()=>virtual(async scope=>{
 const live=join(scope.checkout,"app.js"),html=join(scope.checkout,"index.html");
 const before=await readFile(html);
 await writeFile(live,"external edit");
 await expect(resumePagesJournal(scope,nextPin)).rejects.toThrow(/unowned/);
 expect(await readFile(live,"utf8")).toBe("external edit");
 expect(await readFile(html)).toEqual(before);
 await expect(resumePagesJournal({...scope,pin:"0".repeat(64)},nextPin)).rejects.toThrow(/journal/);
 expect(await readFile(html)).toEqual(before);
}));

test("an abruptly exited managed process can resume from disk in a fresh process",()=>virtual(async scope=>{
 const module=resolve(import.meta.dirname,"ifc-pages-stage-journal.ts");
 const run=(stop:boolean)=>Bun.spawn(["repo","tools","exec","--light","bun","--","-e",
  'const [file,scope,pin,stop,code]=process.argv.slice(1);const {resumePagesJournal}=await import(file);await resumePagesJournal(JSON.parse(scope),pin,step=>{if(stop==="true"&&step.phase==="asset")process.exit(Number(code));});',
  module,JSON.stringify(scope),nextPin,String(stop),String(cases.exitAfterAsset)],{stdout:"ignore",stderr:"pipe"});
 const interrupted=run(true);
 expect(await interrupted.exited).toBe(cases.exitAfterAsset);
 expect(digest(await readFile(join(scope.checkout,".ifc-poc.json")))).toBe(priorPin);
 const successor=run(false);
 expect(await successor.exited).toBe(0);
 expect((await readPinnedStandaloneIfcSite(scope.checkout,nextPin)).size).toBe(10);
}));

test("a partial owned temporary write is retried and an unowned temporary keeps its bytes",()=>virtual(async scope=>{
 const priorNames=(await readPinnedStandaloneIfcSite(prior,priorPin)).keys();
 const nextAssets=await readPinnedStandaloneIfcSite(next,nextPin);
 const names=[...new Set([...priorNames,...nextAssets.keys(),".ifc-poc.json"])].sort();
 const index=names.indexOf("app.js"),temp=join(scope.checkout,".ifc-pub-"+scope.pin.slice(0,12)+"-"+index);
 const source=nextAssets.get("app.js")!;
 await writeFile(temp,source.subarray(0,cases.partialBytes));
 expect((await resumePagesJournal(scope,nextPin)).pin).toBe(nextPin);
 expect(await Bun.file(temp).exists()).toBe(false);
 await writeFile(temp,cases.foreignBytes);
 await expect(resumePagesJournal(scope,priorPin)).rejects.toThrow(/unowned temporary/);
 expect(await readFile(temp,"utf8")).toBe(cases.foreignBytes);
 expect(digest(await readFile(join(scope.checkout,".ifc-poc.json")))).toBe(nextPin);
}));
