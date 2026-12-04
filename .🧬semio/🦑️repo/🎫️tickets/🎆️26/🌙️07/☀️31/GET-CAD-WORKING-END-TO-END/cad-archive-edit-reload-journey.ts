/** 🗃️ Verify a public edited archive survives a browser reload and explicit re-import. */
import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {archiveEditReloadAccepted,archiveVisibleState} from "./cad-archive-edit-reload.ts";
import {assert,awaitBeacon,boot,cad,dismissIntroduction,names,observeArchiveLoads,panelNames,readArchiveLoads,runJourneys,session,type Browser,type Page} from "./journey-kit.ts";

const labels={en:"Import Document",de:"Dokument importieren"} as const;
async function exportArchive(page:Page,language:"en"|"de") {
 const event=page.waitForEvent("download",{timeout:30_000});
 await cad(page).palette(names[language].exportDocument,"editor.exportArtifactDocument");
 const file=await event;assert.match(file.suggestedFilename(),/\.semio-archive$/u);
 const bytes=await readFile(await file.path());assert.ok(bytes.length>0);return bytes;
}
async function journey(browser:Browser,language:"en"|"de") {
 const s=await session(browser,language),{page,eventually}=s,n=names[language],c=cad(page);
 const ids=async()=>{const panes=await Promise.all(n.windows.map(async(name,index)=>archiveVisibleState(index,JSON.parse((await c.window(name).locator("[data-instances-json]").first().getAttribute("data-instances-json"))??"[]"))));return panes.flat().sort();};
 try {
  await observeArchiveLoads(page);assert.ok(await boot(s));await c.awaitDocumentLoaded();await c.openPanel(panelNames[language].artifact);
  await s.step("an edited archive restores its exact document after page reload",async()=>{
   const before=await ids();assert.ok(before.length>0,"edited source document must not be empty");
   await c.palette(n.addObject);
   let edited:string[]=[];await eventually(async()=>{edited=await ids();assert.equal(edited.length,before.length+1);assert.ok(before.every(id=>edited.includes(id)));},30_000);
   const archive=await exportArchive(page,language);
   await page.reload({waitUntil:"domcontentloaded",timeout:60_000});assert.ok(await awaitBeacon(page,Date.now()+300_000));await dismissIntroduction(page);await c.awaitDocumentLoaded();
   await eventually(async()=>{const terminal=(await readArchiveLoads(page)).at(-1)?.terminal;assert.equal(terminal?.state,"ready");assert.equal(typeof terminal?.total,"number");assert.equal(terminal?.completed,terminal?.total);},120_000);
   const prior=(await readArchiveLoads(page)).length;
   const chooser=page.waitForEvent("filechooser",{timeout:20_000});await c.palette(labels[language],"editor.importArtifactDocument");
   await (await chooser).setFiles({name:`cad-edited-${language}.semio-archive`,mimeType:"application/octet-stream",buffer:archive});
   let terminal:Awaited<ReturnType<typeof readArchiveLoads>>[number]["terminal"];
   await eventually(async()=>{const loads=await readArchiveLoads(page);assert.equal(loads.length,prior+1);terminal=loads[prior]!.terminal;assert.equal(terminal?.state,"ready");assert.equal(typeof terminal?.total,"number");assert.equal(terminal?.completed,terminal?.total);},120_000);
   await c.openPanel(panelNames[language].artifact);let restored:string[]=[];
   await eventually(async()=>{restored=await ids();assert.deepEqual(restored,edited);},30_000);
   const after=await exportArchive(page,language);assert.ok(archiveEditReloadAccepted(before,edited,restored,terminal!.state),"edited archive did not round-trip exactly");
   return {before:before.length,edited:edited.length,restored:restored.length,archiveSha256:createHash("sha256").update(archive).digest("hex"),reexportSha256:createHash("sha256").update(after).digest("hex"),terminal};
  });
 } finally {await s.context.close();}
}
if(import.meta.main)await runJourneys("cad-archive-edit-reload-journey",journey);
