import assert from "node:assert/strict";
import {plugin} from "bun";
import {dirname,join} from "node:path";
import {png,raw,values} from "./png-text-reference.ts";
import {rasterPngContentId} from "./raster-png-text-content-id.ts";

const expected=rasterPngContentId(32,32,raw,values);
const without=rasterPngContentId(32,32,raw,[]);
assert.notEqual(expected,without);
const neutral=await Bun.file("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔑️content-hash/🧪️tests/🔣️.json").json();
assert.equal(rasterPngContentId(neutral.image.width,neutral.image.height,Buffer.from(neutral.image.frames[0].rgba8,"base64"),neutral.image.metadata,1,Buffer.from(neutral.image.icc,"base64"),neutral.image.frames[0].delayMs),"raster-asset-"+neutral.digest);

const target=join(import.meta.dir,"🔬️raster-browser-workflow.ts");
let source=await Bun.file(target).text();
const anchor='  console.log("[STAGE] independent PNG pixel oracle passed");';
assert.equal(source.split(anchor).length,2,"Workflow anchor drift");
source=source.replace(anchor,anchor+`
  {
    const originalLayers=JSON.parse((await surface.getAttribute("data-layers-json"))??"[]");
    const previous=new Set(originalLayers.map((layer:{id:string})=>layer.id));
    const editor=surface.getByRole("application",{name:"Image editor"});await editor.focus();
    const consumed=await editor.evaluate((host,bytes)=>{
      const mac=/Mac/.test(navigator.platform);host.dispatchEvent(new KeyboardEvent("keydown",{key:"v",code:"KeyV",ctrlKey:!mac,metaKey:mac,bubbles:true,cancelable:true}));
      const data=new DataTransfer();data.items.add(new File([Uint8Array.from(bytes)],"text.png",{type:"image/png"}));
      const event=new ClipboardEvent("paste",{clipboardData:data,bubbles:true,cancelable:true});
      host.dispatchEvent(event);return event.defaultPrevented;
    },${JSON.stringify([...png])});
    assert(consumed,"PNG paste was not consumed");
    await page.waitForFunction(({selector,ids})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((x:{id:string;name:string})=>!ids.includes(x.id)&&x.name==="Pasted Image"),{selector:composite,ids:[...previous]},{timeout:90000});
    const rows=JSON.parse((await surface.getAttribute("data-layers-json"))??"[]");
    const pasted=rows.filter((x:{id:string;name:string})=>!previous.has(x.id)&&x.name==="Pasted Image");
    assert.equal(pasted.length,1);const layer=pasted[0];assert.equal(typeof layer.imageKey,"string");assert.deepEqual([layer.width,layer.height],[32,32]);
    const archived=await downloadAction(page,EXPORT_ARTIFACT_DOCUMENT_ACTION_ID);
    const archive=decodeDocumentArchiveBytes(archived.bytes);
    const members=archive.members.filter((entry:any)=>entry.reference.artifact_id===layer.imageKey+"-image"&&entry.reference.artifact_kind==="s.stdio.semio"&&entry.reference.standard==="v1"&&entry.reference.subset==="image");
    assert.equal(members.length,1,"Active layer must resolve to one exact archived image child");
    assert.equal(members[0].owner.child_id,${JSON.stringify(expected)},"Active pasted image must retain every text pair and RGBA byte");
    const fresh=await(await browser.newContext(options)).newPage();fresh.on("pageerror",error=>errors.push(error.message));await recordBrowserDiagnostics(fresh);await boot(fresh);
    const [chooser]=await Promise.all([fresh.waitForEvent("filechooser"),action(fresh,IMPORT_ARTIFACT_DOCUMENT_ACTION_ID)]);await chooser.setFiles({name:archived.name,mimeType:"application/octet-stream",buffer:archived.bytes});
    await fresh.locator('[data-notice-code="shell.documentTransfer.imported"]').waitFor({timeout:90000,state:"attached"});
    await fresh.waitForFunction(({selector,id,key})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((x:{id:string;imageKey:string})=>x.id===id&&x.imageKey===key),{selector:composite,id:layer.id,key:layer.imageKey},{timeout:90000});
    const reopened=await downloadAction(fresh,EXPORT_ARTIFACT_DOCUMENT_ACTION_ID);const reopenedMembers=decodeDocumentArchiveBytes(reopened.bytes).members.filter((entry:any)=>entry.reference.artifact_id===layer.imageKey+"-image");
    assert.equal(reopenedMembers.length,1);assert.equal(reopenedMembers[0].owner.child_id,${JSON.stringify(expected)});await fresh.context().close();
    await action(page,"undo");await page.waitForFunction(({selector,id})=>!JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((x:{id:string})=>x.id===id),{selector:composite,id:layer.id},{timeout:30000});
    await action(page,"redo");await page.waitForFunction(({selector,id})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((x:{id:string})=>x.id===id),{selector:composite,id:layer.id},{timeout:30000});
    const restored=await downloadAction(page,EXPORT_ARTIFACT_DOCUMENT_ACTION_ID);
    const after=decodeDocumentArchiveBytes(restored.bytes).members.filter((entry:any)=>entry.reference.artifact_id===layer.imageKey+"-image");
    assert.equal(after.length,1);assert.equal(after[0].owner.child_id,${JSON.stringify(expected)});
    assert.deepEqual(errors,[]);
    console.log("[CLIPBOARD PNG TEXT] active layer archive child identity, ordered text, RGBA and Undo/Redo passed",${JSON.stringify(expected)});
    await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
`);
new Bun.Transpiler({loader:"ts"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[CLIPBOARD PNG TEXT] hash fixture and browser syntax checked; no browser executed",{expected,without});process.exit(0)}
throw new Error("Diagnostic disabled: archive member mapping is not established; use a typed parent snapshot inspector");
await plugin({name:"raster-png-text-active-child",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
