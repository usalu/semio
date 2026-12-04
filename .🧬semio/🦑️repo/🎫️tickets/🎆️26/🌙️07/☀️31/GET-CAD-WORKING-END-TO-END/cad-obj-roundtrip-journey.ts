import {mkdir} from "node:fs/promises";
import {compareCadMeshes,inspectCadMesh} from "./cad-export-geometry.ts";
import {compareTriangles,inspectObjWinding,renderedObj,type SceneRow} from "./cad-roundtrip-geometry.ts";
import {assert,boot,cad,join,names,noticesSeen,observeArchiveLoads,out,panelNames,readArchiveLoads,recordNotices,runJourneys,session,type Browser,type Page} from "./journey-kit.ts";

type PlacedSceneRow=SceneRow & {position:number[];rotation:number[];scale:number[]};

async function activateShape(page:Page,name:string){
 await page.getByRole("tab",{name,exact:true}).click({timeout:15000});
 await page.getByRole("tabpanel",{name,exact:true}).locator("[data-slot='window'][data-active='true']").waitFor({state:"visible",timeout:15000});
}

async function chooseObj(page:Page){const trigger=page.locator("[data-slot='select-trigger']:visible").filter({hasText:/^(STEP|OBJ|STL)$/u}).first();await trigger.waitFor({state:"visible",timeout:10000});await trigger.click();await page.getByRole("option",{name:"OBJ",exact:true}).first().click({timeout:5000});await page.locator("[id$='action.saveCurrent.execute']:visible").first().click({timeout:8000});}

/** 🧊️ Verifies the real download and picker in independent CAD documents. */
export async function runObjRoundTrip(browser:Browser,language:"en"|"de"){
 const original=await session(browser,language),n=names[language],c=cad(original.page);
 let originalOpen=true;
 try{
  await boot(original);await c.awaitDocumentLoaded();await c.openPanel(panelNames[language].artifact);
  await original.step("export OBJ and import it into a fresh document",async()=>{
   const directory=join(out,"obj-roundtrip");await mkdir(directory,{recursive:true});
   await activateShape(original.page,n.windows[0]);
   const download=original.page.waitForEvent("download",{timeout:30000});await c.palette(n.saveCurrent,"window-action.saveCurrent");await original.settle(1500);await chooseObj(original.page);const file=await download;assert.match(file.suggestedFilename(),/\.obj$/iu);const path=join(directory,`${language}-roundtrip.obj`);await file.saveAs(path);const exported=new Uint8Array(await Bun.file(path).arrayBuffer()),witness=inspectCadMesh("OBJ",exported);
   assert.deepEqual(original.faults,[],`export document faults: ${JSON.stringify(original.faults)}`);
   await original.shot("exported-obj");
   await original.context.close();
   originalOpen=false;
   const fresh=await session(browser,language),d=cad(fresh.page);
   try{
    await observeArchiveLoads(fresh.page);await boot(fresh);await d.awaitDocumentLoaded();await d.openPanel(panelNames[language].artifact);await recordNotices(fresh.page);
    await fresh.eventually(async()=>{const terminal=(await readArchiveLoads(fresh.page)).at(-1)?.terminal;assert.equal(terminal?.state,"ready");assert.equal(terminal?.completed,terminal?.total);},120000);
    const scene=async():Promise<PlacedSceneRow[]> => (await Promise.all(n.windows.map(async(name,pane)=>d.window(name).locator("[data-instances-json]").first().evaluate((element,paneIndex)=>{const instances=JSON.parse(element.getAttribute("data-instances-json")??"[]") as {id:string;meshId?:string;position:number[];rotation:number[];scale:number[]}[];const meshes=JSON.parse(element.getAttribute("data-meshes-json")??"[]") as {id:string;data?:{positions:number[];indices:number[]}}[];const byId=new Map(meshes.map(mesh=>[mesh.id,mesh.data]));return instances.filter(instance=>instance.meshId).map(instance=>({id:`${paneIndex}:${instance.id}`,meshId:instance.meshId!,position:instance.position,rotation:instance.rotation,scale:instance.scale,positions:byId.get(instance.meshId!)?.positions??[],indices:byId.get(instance.meshId!)?.indices??[]}));},pane)))).flat().sort((a,b)=>a.id.localeCompare(b.id));
    await activateShape(fresh.page,n.windows[0]);
    const before=await scene(),prior=new Set(before.map(row=>row.id));
    const chooser=fresh.page.waitForEvent("filechooser",{timeout:20000});await d.palette(n.loadRaw,"editor.loadRawRequest");await(await chooser).setFiles([path]);
    let added:PlacedSceneRow[]=[];await fresh.eventually(async()=>{const rows=await scene();added=rows.filter(row=>!prior.has(row.id));assert.equal(added.length,1,`expected one imported instance; notices ${JSON.stringify(await noticesSeen(fresh.page))}`);assert.match(added[0]!.id,/^0:/u,"imported instance is outside the addressed Shape pane");assert.deepEqual(rows.filter(row=>prior.has(row.id)),before);assert.ok(added[0]!.positions.length>=9&&added[0]!.indices.length>=3);},30000);
    const {position,rotation,scale}=added[0]!;assert.deepEqual(position,[0,0,0]);assert.deepEqual(rotation,[0,0,0,1]);assert.deepEqual(scale,[1,1,1]);
    const imported=renderedObj(added[0]!),rendered=inspectCadMesh("OBJ",imported);compareCadMeshes(witness,rendered);const count=compareTriangles(exported,imported);
    const winding=inspectObjWinding(exported);assert.equal(winding.nonTwoUse,0);assert.equal(winding.sameDirection,0);
    await d.palette(n.undo);await fresh.eventually(async()=>assert.deepEqual(await scene(),before),20000);
    const importedScene=[...before,...added].sort((a,b)=>a.id.localeCompare(b.id));
    await d.palette(n.redo);await fresh.eventually(async()=>assert.deepEqual(await scene(),importedScene),20000);
    await fresh.settle(3000);assert.ok(!(await noticesSeen(fresh.page))["shell.documentTransfer.import-failed"]);assert.deepEqual(fresh.faults,[],`fresh document faults: ${JSON.stringify(fresh.faults)}`);
    return {file:file.suggestedFilename(),bytes:exported.length,archive:"ready",before:before.length,imported:added[0]!.id,exported:witness,rendered,trianglesCompared:count,winding,placement:{position,rotation,scale},undoRedo:true};
    }catch(error){
     await fresh.shot("roundtrip-import-failure").catch(()=>undefined);
     const notices=await noticesSeen(fresh.page).catch(()=>({}));
     throw new Error(`${String(error)}; fresh notices ${JSON.stringify(notices)}; fresh faults ${JSON.stringify(fresh.faults.slice(0,6))}`,{cause:error});
    }finally{await fresh.context.close();}
  });
 }finally{if(originalOpen)await original.context.close();}
}
if (import.meta.main) await runJourneys("cad-obj-roundtrip-journey", runObjRoundTrip);
