import assert from "node:assert/strict";
import { plugin } from "bun";
import { dirname, join } from "node:path";
import { apng } from "./apng-two-frame.ts";

const target = join(import.meta.dir, "🔬️raster-browser-workflow.ts");
let source = await Bun.file(target).text();
const initialPanel = "    await row.and(page.getByRole(\"treeitem\", { selected: true })).waitFor({ state: \"visible\", timeout: 30_000 });\n    await panel.click();\n  }\n  const canvasWitness";
assert.equal(source.split(initialPanel).length,2,"Mounted initial Artifact panel anchor changed");
source = source.replace(initialPanel,"    await row.and(page.getByRole(\"treeitem\", { selected: true })).waitFor({ state: \"visible\", timeout: 30_000 });\n    if (await panel.getAttribute(\"aria-pressed\") !== \"true\" && await panel.getAttribute(\"aria-selected\") !== \"true\") await panel.click();\n  }\n  const canvasWitness");
const browserArguments = "args: [\"--enable-unsafe-webgpu\", \"--ignore-gpu-blocklist\"]";
assert.equal(source.split(browserArguments).length,2,"Mounted browser arguments anchor changed");
source = source.replace(browserArguments,"args: process.env.RASTER_APNG_SOFTWARE_COMPOSITOR === \"1\" ? [\"--disable-gpu\"] : [\"--enable-unsafe-webgpu\", \"--ignore-gpu-blocklist\"]");
const anchor = '  console.log("[STAGE] independent PNG pixel oracle passed");';
assert.equal(source.split(anchor).length, 2, "Public PNG workflow anchor changed");
source = source.replace(anchor, anchor + `
  {
    const language=process.env.RASTER_APNG_NOTICE_LANGUAGE??"en";
    assert(["en","de"].includes(language));
    const prior=await surface.getAttribute("data-layers-json");assert(prior);
    const ids=JSON.parse(prior).map((layer:{id:string})=>layer.id);
    const paste=async (bytes:number[])=>{
      const editor=surface.getByRole("application",{name:language==="de"?"Bildeditor":"Image editor"});
      await editor.focus();
      const consumed=await editor.evaluate((host,pngBytes)=>{
        const mac=/Mac/.test(navigator.platform);
        host.dispatchEvent(new KeyboardEvent("keydown",{key:"v",code:"KeyV",ctrlKey:!mac,metaKey:mac,bubbles:true,cancelable:true}));
        const data=new DataTransfer();
        data.items.add(new File([Uint8Array.from(pngBytes)],"clipboard.png",{type:"image/png"}));
        const event=new ClipboardEvent("paste",{clipboardData:data,bubbles:true,cancelable:true});
        host.dispatchEvent(event);
        return event.defaultPrevented;
      },bytes);
      assert(consumed,"Public browser Paste must consume this PNG MIME payload");
    };
    if(language==="de")await seatLocale(page,"de");
    await paste(${JSON.stringify([...apng])});
    const result=await page.waitForFunction(({selector,ids})=>{
      const layers=JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]");
      const layer=layers.find((v:{id:string})=>!ids.includes(v.id));
      const notice=document.querySelector('[data-notice-code="raster.import.animated-png"]');
      const terminal=document.querySelector('[data-notice-code="actor-poll.terminal"]');
      if(terminal)return {kind:"terminal",text:terminal.textContent};
      if(layer)return {kind:"accepted",layer:{id:layer.id,width:layer.width,height:layer.height}};
      return notice?{kind:"refused",text:notice.textContent}:false;
    },{selector:composite,ids},{timeout:90000});
    const outcome=await result.jsonValue();await result.dispose();
    console.log("[CLIPBOARD APNG]",JSON.stringify(outcome));
    if(outcome.kind==="accepted"){
      if(language==="de")await seatLocale(page,"en");
      const exported=(await png(page)).data;
      let red=0,blue=0;
      for(let i=0;i<exported.length;i+=4){
        if(exported[i]===255&&exported[i+1]===0&&exported[i+2]===0&&exported[i+3]===255)red++;
        if(exported[i]===0&&exported[i+1]===0&&exported[i+2]===255&&exported[i+3]===255)blue++;
      }
      console.log("[CLIPBOARD APNG DEFAULT FRAME]",{red,blue});
    }
    assert.equal(outcome.kind,"refused","Clipboard APNG requires an explicit refusal until its frames can be edited");
    assert.match(outcome.text??"",language==="de"?/Animierte PNG-Dateien werden nicht unterstützt[.]/:/Animated PNG files are not supported[.]/);
    assert.deepEqual(JSON.parse((await surface.getAttribute("data-layers-json"))??"[]"),JSON.parse(prior),"Refusal must preserve the layer stack");
    if(language==="de")await seatLocale(page,"en");
    assert.deepEqual((await png(page)).data,before.data,"Refused Clipboard input must preserve exact original RGBA");
    await action(page,"undo");
    await page.waitForFunction(({selector,ids})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").every((v:{id:string})=>v.id!==ids.at(-1)),{selector:composite,ids},{timeout:30000});
    assert.deepEqual((await png(page)).data,Buffer.alloc(before.data.length),"Undo after refusal must undo the previous import");
    await action(page,"redo");await waitForImportedAsset(page,originalAsset);
    assert.deepEqual((await png(page)).data,before.data,"Redo must recover the previous import exactly");

    const width=6,height=4,pixels=Buffer.alloc(width*height*4);
    for(let i=0;i<pixels.length;i+=4)pixels.set([95+i,63,224-i,255],i);
    const bytes=await sharp(pixels,{raw:{width,height,channels:4}}).png().toBuffer();
    assert.deepEqual(await sharp(bytes).ensureAlpha().raw().toBuffer(),pixels);
    if(language==="de")await seatLocale(page,"de");
    await paste(Array.from(bytes));
    const present=async (wanted:boolean)=>page.waitForFunction(({selector,ids,width,height,wanted})=>{
      const layers=JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]");
      return layers.some((v:{id:string;width:number;height:number})=>!ids.includes(v.id)&&v.width===width&&v.height===height)===wanted;
    },{selector:composite,ids,width,height,wanted},{timeout:90000});
    await present(true);
    if(language==="de")await seatLocale(page,"en");
    const expected=Buffer.from(before.data),left=(before.info.width-width)/2,top=(before.info.height-height)/2;
    for(let y=0;y<height;y++)pixels.copy(expected,((top+y)*before.info.width+left)*4,y*width*4,(y+1)*width*4);
    assert.deepEqual((await png(page)).data,expected,"Valid recovery Paste must render every expected RGBA byte");
    await action(page,"undo");await present(false);
    assert.deepEqual((await png(page)).data,before.data);
    await action(page,"redo");await present(true);
    assert.deepEqual((await png(page)).data,expected);
    assert.deepEqual(errors,[]);
    console.log("[CLIPBOARD APNG] localized refusal, actor recovery, valid Paste and exact Undo/Redo passed",language);
    await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
`);
new Bun.Transpiler({ loader: "ts" }).transformSync(source);
if(process.argv.includes("--check")) {
  console.log("Clipboard APNG workflow anchors and syntax verified");
  process.exit(0);
}
await plugin({
  name: "raster-clipboard-apng-refusal",
  setup(builder) {
    builder.onLoad({filter: /raster-browser-workflow[.]ts$/}, () => ({
      contents: source, loader: "ts", resolveDir: dirname(target),
    }));
  },
});
await import(target);
