import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import vectors from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-spatial-cases.json";
const directory=resolve(import.meta.dirname,"🗑️generated/edition-spatial-harness");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
for(const row of vectors.cases)test(row.edition+" lazy worker hierarchy survives cancel, replay and undo",async()=>{
 const original=await readFile(row.fixture,"utf8"),source=original.replace(/ENDSEC;\s*END-ISO-10303-21;/u,row.additions.join("\n")+"\nENDSEC;\nEND-ISO-10303-21;");
 const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch();
 try {
  const page=await browser.newPage();await page.goto(origin+"/404.html");
  const result=await page.evaluate(async({edition,source,parents})=>{
   const {EditionSession}=await import("./edition-session.js");
   const session=new EditionSession(edition,new Blob([source],{type:"application/x-ifc"}));
   try {
    await session.open(source,{});
    const selected=BigInt(edition==="IFC4"?"30":"17");
    await session.edit({kind:"set",id:selected,value:"Renamed"}, {});
    const first=await session.readSpatial({});
    const controller=new AbortController();let sawProgress=false;
    const aborted=await session.readSpatial({signal:controller.signal,progress:event=>{
      if(event.phase==="spatial-entities"){sawProgress=true;controller.abort();}
    }}).then(()=>false,()=>true);
    const recovered=await session.readSpatial({});
    const canUndo=session.canUndo,undo=await session.edit({kind:"undo"},{}),redo=await session.edit({kind:"redo"},{});
    return{first:parents.map(([id])=>first.parentById.get(id)),recovered:parents.map(([id])=>recovered.parentById.get(id)),aborted,sawProgress,canUndo,undo:undo.value,redo:redo.value};
   } finally {session.close();}
  },{edition:row.edition,source,parents:row.parents});
  expect(result.first).toEqual(row.parents.map(([,parent])=>parent));
  expect(result.recovered).toEqual(result.first);
  expect(result.aborted).toBe(true);expect(result.sawProgress).toBe(true);expect(result.canUndo).toBe(true);
  expect(result.redo).toBe("Renamed");
  expect(result.undo).toBe(row.edition==="IFC4"?"NOTDEFINED":"Placed Wall");
 }finally{await browser.close();await closeStaticSite(server);}
},120000);
