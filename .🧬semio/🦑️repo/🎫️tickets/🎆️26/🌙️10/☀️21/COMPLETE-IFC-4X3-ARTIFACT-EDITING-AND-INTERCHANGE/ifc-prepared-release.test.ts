/** 🧪 Exercises the R373 source cut and Pages ordering against authentic packages. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {cp,mkdir,mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {basename,join,resolve} from "node:path";
import {captureInstalledR372} from "./ifc-r372-installed.ts";
import {portableRepeatViewport} from "./ifc-r373-portable.ts";
import {prepareIfcSourceJournal,resumeIfcSourceJournal} from "./ifc-source-stage-journal.ts";
import {preparePagesJournal} from "./ifc-pages-stage-journal.ts";
import {publishIfcPreparedRelease} from "./ifc-prepared-release.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const generated=resolve(import.meta.dirname,"🗑️generated"),prior="42e3fa04479139d1c953e33a0ec97c8ff0b775cff752356b9c4d090a635f80d6";
const next="97b053b2a090ff9f150721fb2913cb5682a145c2dcfe8707c190eb4b9e7911f4";
test("separately interrupted source and Pages changes converge in the exact R373 release order",async()=>{
 const isolated=await mkdtemp(join(generated,"prepared-r373-"));
 try{
  const {installed}=captureInstalledR372(),{updates,plan}=portableRepeatViewport(installed);
  const local=new Map(Array.from(updates,([file,text])=>[basename(file),text]));
  const sourceRoot=join(isolated,"source"),checkout=join(isolated,"site");
  await mkdir(sourceRoot);await cp(join(generated,"r372-auth"),checkout,{recursive:true});await mkdir(join(checkout,".git"));
  for(const entry of plan)if(entry.before){
   const content=installed.get(resolve(entry.file))!;
   await writeFile(join(sourceRoot,basename(entry.file)),content);
  }
  const scope={version:1,scope:"ifc-standalone-repeat-viewport",files:plan.map(row=>({...row,file:basename(row.file)}))};
  const source=await prepareIfcSourceJournal({root:sourceRoot,journal:join(isolated,"source-cut"),plan:scope,
   pin:createHash("sha256").update(JSON.stringify(scope,null,2)+"\n").digest("hex"),readNext:file=>local.get(file)!});
  const pages=await preparePagesJournal({checkout,journal:join(isolated,"pages-cut"),candidate:join(generated,"repeat-portable-auth"),priorPin:prior,nextPin:next});
  await expect(resumeIfcSourceJournal(source,async()=>{},()=>{throw Error("source stopped");})).rejects.toThrow("source stopped");
  expect((await readPinnedStandaloneIfcSite(checkout,prior)).size).toBe(10);
  const events:string[]=[];
  let interrupted=true;
  const verify=async()=>events.push("owner");
  const ready={source,pages,nextPin:next,verify:async()=>{await verify();},
   rebuild:async()=>{events.push("rebuild");return (await inspectStandaloneIfcPages(join(generated,"repeat-portable-a"))).sha256;},
   checkPhysical:async()=>{events.push("physical");expect((await readPinnedStandaloneIfcSite(checkout,next)).size).toBe(10);},
   onPagesStep:()=>{events.push("pages");if(interrupted)throw Error("Pages stopped");}};
  await expect(publishIfcPreparedRelease(ready)).rejects.toThrow("Pages stopped");
  expect(events).not.toContain("physical");
  for(const [name,bytes] of local)expect(await readFile(join(sourceRoot,name),"utf8")).toBe(bytes);
  interrupted=false;
  expect(await publishIfcPreparedRelease(ready)).toMatchObject({pin:next,assets:10});
  expect(events.filter(event=>event==="physical")).toHaveLength(1);
  expect(events.indexOf("rebuild")).toBeLessThan(events.indexOf("pages"));
 }finally{await rm(isolated,{recursive:true,force:true});}
},30000);
