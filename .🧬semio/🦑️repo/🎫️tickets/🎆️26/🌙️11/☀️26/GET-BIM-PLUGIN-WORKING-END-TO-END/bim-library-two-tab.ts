import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createDriver, launchEditorPage } from "./bim-editor-driver.ts";
import { openDocumentLabel, readLibraryRows, requireLibraryDocument } from "./bim-document-list.ts";
import { readBrowserLibrarySaveV1 } from "./bim-browser-library-save.mjs";
import { parseScenarioOptions } from "./bim-model-from-scratch-plan.ts";

type Model = { walls: Record<string, any> };
type Saved = { key:string; revision:number; sha256:string; savedAtMs:number };
type Ports = { saved(id:string,phase:"before"|"edited"|"reopened"):Promise<Saved>; start():Promise<{id:string;model:Model}>; openFollower(id:string):Promise<{id:string;follower:boolean}>; takeOver():Promise<boolean>; read():Promise<Model>; edit():Promise<Model>; reload():Promise<Model>; evidence(step:string):Promise<void> };
const walls = (model:Model) => { assert.ok(model && model.walls && typeof model.walls === "object" && !Array.isArray(model.walls), "Missing native wall inventory"); return model.walls; };

/** 🤝 Verifies the same saved library entry transfers writer custody and keeps its edits across reload. */
export async function checkLibraryHandoffV1(ports:Ports) {
 const {id,model:before}=await ports.start();assert.ok(id,"No library identity");const old=walls(before);assert.ok(Object.keys(old).length>0,"Initial document has no walls");
 const prior=await ports.saved(id,"before");assert.equal(prior.key,id);assert.ok(Number.isSafeInteger(prior.revision)&&prior.revision>0);assert.match(prior.sha256,/^[a-f0-9]{64}$/u);
 const follower=await ports.openFollower(id);assert.equal(follower.id,id,"Second page opened a different library entry");assert.equal(follower.follower,true,"Second page did not become a follower");await ports.evidence("follower");
 assert.equal(await ports.takeOver(),true,"Writer handover did not complete");assert.deepEqual(walls(await ports.read()),old,"Handover changed existing walls");await ports.evidence("handover");
 const after=walls(await ports.edit());for(const [key,value] of Object.entries(old))assert.deepEqual(after[key],value,`Existing wall changed: ${key}`);
 const added=Object.keys(after).filter(key=>!Object.hasOwn(old,key));assert.equal(added.length,1,"Expected one new wall");assert.equal(Object.keys(after).length,Object.keys(old).length+1,"Unexpected wall inventory");
 const line=after[added[0]!]!.axis?.Line;for(const [point,x,y] of [[line?.start,0,3],[line?.end,4,3]] as const)assert.ok(Number.isFinite(point?.x)&&Number.isFinite(point?.y)&&Math.hypot(point.x-x,point.y-y)<1e-5,"New wall has wrong geometry");
 const stored=await ports.saved(id,"edited");assert.equal(stored.key,id);assert.ok(stored.revision>prior.revision,"Edited library revision did not advance");assert.notEqual(stored.sha256,prior.sha256,"Edited library checkpoint did not change");
 assert.deepEqual(walls(await ports.reload()),after,"Reopened walls differ from the saved edit");const reopened=await ports.saved(id,"reopened");assert.deepEqual(reopened,stored,"Reopened library checkpoint changed");await ports.evidence("reopened");return {id,prior,stored,reopened};
}

/** 🖥️ Uses the existing document library, viewer state, takeover button and native JSON export. */
export async function runLibraryHandoffBrowserV1(url:string,out:string) {
 await mkdir(out,{recursive:true});const {browser,page,errors}=await launchEditorPage("en");const context=page.context();let second:any;
 const a=createDriver(page,url,out,"en"), name=`Two Tab Handoff ${Date.now()}`;
 const status=(p:any,value:string)=>p.locator(`[data-semio-save-state="${value}"]`).first().waitFor({state:"visible",timeout:60000});
 const library=async(driver:any)=>{await driver.idle();await driver.press("ControlOrMeta+o");const root=driver.page.locator("[data-semio-document-library]").first();await root.waitFor({state:"visible",timeout:30000});return root;};
 const snapshot=async(driver:any,file:string):Promise<Model>=>JSON.parse((await driver.download(file,()=>driver.action("plan","exportModel",{format:"json"}))).toString("utf8"));
 const editWall=async(driver:any,from:string,to:string)=>{await driver.show("plan");await driver.arm("w");await driver.enter(from);await driver.enter(to);await driver.idle();await driver.settle(2000);};
 let b:any, entryId="", initialRevision=0;
 try {
  const receipt=await checkLibraryHandoffV1({
   saved:async(id,phase)=>{const target=phase==="before"?page:second;for(let attempt=0;attempt<30;attempt++){await status(target,"saved");const head=await readBrowserLibrarySaveV1(target,id);if(phase==="before"){initialRevision=head.revision;return head;}if(phase==="reopened"||head.revision>initialRevision)return head;await target.waitForTimeout(1000);}throw Error("Edited library checkpoint did not advance");},
   start:async()=>{await a.boot();await a.idle();await a.press("Shift+F2");const field=page.getByRole("textbox",{name:/^(New name|Neuer Name)$/u}).first();await field.waitFor({state:"visible",timeout:10000});await a.click(field);await a.press("ControlOrMeta+a");await a.type(name);await a.press("Enter");await a.settle(1500);await editWall(a,"0, 0","4<0");await status(page,"saved");const root=await library(a);const row=requireLibraryDocument(await root.evaluate(readLibraryRows),name,"en");assert.equal(row.current,true,"First entry is not current");entryId=row.id;await a.press("Escape");return {id:row.id,model:await snapshot(a,"handoff-before.json")};},
   openFollower:async(id)=>{second=await context.newPage();second.on("pageerror",(error:Error)=>errors.push(error.message));b=createDriver(second,url,out,"en");await second.goto(`${url}/`,{waitUntil:"domcontentloaded",timeout:120000});await b.ready();const root=await library(b);const row=requireLibraryDocument(await root.evaluate(readLibraryRows),name,"en");assert.equal(row.id,id,"Library identity changed");await b.click(root.getByRole("button",{name:openDocumentLabel(name,"en"),exact:true}));await root.waitFor({state:"hidden",timeout:60000});await status(second,"browser-follower");const again=await library(b);const opened=requireLibraryDocument(await again.evaluate(readLibraryRows),name,"en");assert.equal(opened.current,true,"Second entry is not current");await b.press("Escape");return {id:opened.id,follower:true};},
   takeOver:async()=>{const owner=second.locator('[data-semio-save-state="browser-follower"]').first();await owner.getByRole("button",{name:"Edit here (take over from the other tab)",exact:true}).click();await status(second,"saved");await status(page,"browser-follower");return true;},
   read:async()=>snapshot(b,"handoff-taken.json"),
   edit:async()=>{await editWall(b,"0, 3","4<0");await status(second,"saved");return snapshot(b,"handoff-edited.json");},
   reload:async()=>{await b.reload();await status(second,"saved");const root=await library(b);const row=requireLibraryDocument(await root.evaluate(readLibraryRows),name,"en");assert.equal(row.id,entryId,"Reload opened a different library entry");assert.equal(row.current,true,"Reload did not reopen the same entry");await b.press("Escape");return snapshot(b,"handoff-reopened.json");},
   evidence:async(step)=>{await second.screenshot({path:join(out,`library-handoff-${step}.png`)});if(step==="handover")await page.screenshot({path:join(out,"library-handoff-former-writer.png")});},
  });
  assert.deepEqual(errors,[],"Browser page errors");assert.deepEqual(a.notes,[],"First page driver findings");assert.deepEqual(b.notes,[],"Second page driver findings");await writeFile(join(out,"library-handoff.json"),JSON.stringify({transport:"browser-library",name,result:"passed",...receipt},null,2)+"\n");
 } finally {await browser.close();}
}

if(import.meta.main){const options=parseScenarioOptions(process.argv.slice(2),process.env);await runLibraryHandoffBrowserV1(options.url,options.out);}
