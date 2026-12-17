import {plugin} from "bun";
import {readFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import assert from "node:assert/strict";
const root=import.meta.dir,target=join(root,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8"),stage=await readFile(join(root,"raster-os-clipboard-outbound-stage.ts"),"utf8");
const once=(needle:string,replacement:string)=>{assert.equal(source.split(needle).length,2,"Workflow anchor changed");source=source.replace(needle,replacement)};
const context="  const page = await (await browser.newContext(options)).newPage();";
const memory=process.env.RASTER_CLIPBOARD_MEMORY==="1";
once(context,`  const context = await browser.newContext({...options,permissions:["clipboard-read","clipboard-write"]});
  const page = await context.newPage();
  await page.addInitScript((memory:boolean)=>{
    (globalThis as any).__rasterSystemPngWrites=0;
    if(memory){
      let items:ClipboardItem[]=[];let text="";
      Object.defineProperty(navigator,"clipboard",{configurable:true,value:{
        write:async(value:ClipboardItem[])=>{const copy:ClipboardItem[]=[];for(const item of value){const data:Record<string,Blob>={};for(const type of item.types)data[type]=await item.getType(type);copy.push(new ClipboardItem(data));}items=copy;if(items.some(item=>item.types.includes("image/png")))(globalThis as any).__rasterSystemPngWrites++;},
        read:async()=>items,writeText:async(value:string)=>{text=value;items=[new ClipboardItem({"text/plain":new Blob([value],{type:"text/plain"})})]},readText:async()=>text,
      }});
      for(const kind of ["copy","cut"])window.addEventListener(kind,event=>{if(event.isTrusted)event.preventDefault();},true);
      window.addEventListener("paste",event=>{if(!event.isTrusted)return;event.preventDefault();event.stopImmediatePropagation();const data=new DataTransfer();if(text)data.setData("text/plain",text);document.dispatchEvent(new ClipboardEvent("paste",{clipboardData:data,bubbles:true,cancelable:true}));},true);
    }else{
      const clipboard=navigator.clipboard,write=clipboard.write.bind(clipboard);
      Object.defineProperty(clipboard,"write",{configurable:true,value:async(items:ClipboardItem[])=>{await write(items);if(items.some(item=>item.types.includes("image/png")))(globalThis as any).__rasterSystemPngWrites++;}});
    }
  }, ${memory});`);
const anchor='  await imported.panel.click();\n  if (process.env.RASTER_CHECK_PICK_LAYERS === "1") {';
once(anchor,'  await imported.panel.click();\n'+stage+'\n  if (process.env.RASTER_CHECK_PICK_LAYERS === "1") {');
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[OS CLIPBOARD] anchors and syntax verified");process.exit(0)}
if(!memory){
assert.equal(process.platform,"linux","Real clipboard test requires a separately owned Linux Xvfb display");
assert(process.env.DISPLAY&&process.env.RASTER_ISOLATED_X_DISPLAY===process.env.DISPLAY,"DISPLAY must match an independently verified isolated Xvfb display");
assert(process.env.RASTER_BROWSER_HEADED==="1","Use headed Chromium on the isolated X display");
}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass candidate URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";process.env.RASTER_RESIZE_ASYMMETRIC="1";
await plugin({name:"raster-os-clipboard-acceptance",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}))}});
await import(target);
