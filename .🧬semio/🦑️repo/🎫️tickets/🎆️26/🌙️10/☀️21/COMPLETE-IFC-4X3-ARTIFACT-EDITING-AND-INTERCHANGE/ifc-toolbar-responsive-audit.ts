/** ⌨️ Exercises toolbar focus and native downloads across the current desktop, mobile, and tablet layout. */
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium,type Page} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const [directoryArg,pin]=process.argv.slice(2);
const directory=resolve(directoryArg!);
assert.equal((await inspectStandaloneIfcPages(directory)).sha256,pin);
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
const initialSize=await readFile(resolve(directory,"wall.ifc"));

async function navigateToolbar(page:Page,first:string,target:string,container:string){
  const toolbar=page.locator(container);
  await page.locator(first).focus();
  for(let i=0;i<14;i++){
    const current=await page.evaluate(()=>document.activeElement?.id);
    if("#"+current===target)break;
    await page.keyboard.press("Tab");
  }
  assert.equal(await page.evaluate(()=>document.activeElement?.id),target.slice(1));
  return toolbar.evaluate((root,selector)=>{
    const target=root.querySelector(selector);
    if(!target)throw Error("Toolbar target not owned");
    const a=target.getBoundingClientRect(),b=root.getBoundingClientRect();
    return {visible:a.left>=b.left-1&&a.right<=b.right+1,scrolled:root.scrollLeft>0,overflow:root.scrollWidth>root.clientWidth+1};
  },target);
}

const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
try {
  for(const [width,height,locale] of [[1280,900,"en"],[320,780,"de"],[768,1024,"en"]] as const){
    const page=await browser.newPage({viewport:{width,height},acceptDownloads:true});
    try{
      await page.goto(origin);
      await page.locator("#language").selectOption(locale);
      await page.locator("#sample").click();
      await page.locator("#download-preview:enabled").waitFor();
      const bounds=()=>page.evaluate(()=>({viewport:document.documentElement.clientWidth,contents:document.documentElement.scrollWidth}));
      let rendered=await bounds();
      assert.ok(rendered.contents<=rendered.viewport+1,JSON.stringify({width,rendered}));
      const file=await navigateToolbar(page,"#export","#draft-save",".file-actions");
      const camera=await navigateToolbar(page,"#left","#fit",".camera-movement");
      assert.ok(file.visible&&camera.visible,JSON.stringify({width,file,camera}));
      await page.keyboard.press("Enter");
      const [asset]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      assert.deepEqual(await readFile(await asset.path()),initialSize);
      rendered=await bounds();
      assert.ok(rendered.contents<=rendered.viewport+1,JSON.stringify({width,rendered}));
      console.log(JSON.stringify({width,locale,file,camera,originalExport:true,documentWidth:rendered.contents}));
    }finally{await page.close();}
  }
  assert.equal((await inspectStandaloneIfcPages(directory)).sha256,pin);
}finally{await browser.close();await closeStaticSite(server);}
