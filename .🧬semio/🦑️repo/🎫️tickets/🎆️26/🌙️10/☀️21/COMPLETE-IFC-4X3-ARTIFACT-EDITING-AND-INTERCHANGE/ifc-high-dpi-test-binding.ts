/** 🧪 Runs the exact mapped IFC browser journey at a real two-pixel device scale. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {plugin} from "bun";
const root=import.meta.dirname,file=resolve(root,"ifc-mixed-editor-browser.test.ts");
function once(source:string,before:string,after:string){
 assert.equal(source.split(before).length,2,before);
 return source.replace(before,()=>after);
}
plugin({name:"ifc-high-dpi-exact-browser",setup(build){
 build.onLoad({filter:/[/\\]ifc-mixed-editor-browser[.]test[.]ts$/u},({path})=>{
  if(path!==file)return;
  let source=readFileSync(path,"utf8");
  assert.equal(new Bun.CryptoHasher("sha256").update(source).digest("hex"),"4e18fcc28c48f6db19f5509ca3b40506fe78090c8b41d968b7f3aeafc043ef84");
  source=once(source,'const installed=process.env.IFC_REPEAT_INSTALLED_TEST==="1";','const installed=true;');
  source=once(source,'(process.env.IFC_POC_TEST_DIR??"🗑️generated/repeat-cpu4-auth")','"🗑️generated/high-dpi-auth"');
  source=once(source,"97b053b2a090ff9f150721fb2913cb5682a145c2dcfe8707c190eb4b9e7911f4","a6c334a616b95874590a4f468bb8937e7059a913a870963fa2acd6bd27bd078c");
  source=once(source,'viewport:{width:1280,height:900},acceptDownloads:true','viewport:{width:1600,height:1100},deviceScaleFactor:2,acceptDownloads:true');
  source=once(source,'image instanceof ImageData&&image.width===this.canvas.width&&image.height===this.canvas.height&&','image instanceof ImageData&&image.width<=1024&&image.height<=1024&&this.canvas.width*this.canvas.height>2_097_152&&');
  source=once(source,'expect(await viewPixels(page,false)).toEqual(expected);','expect(await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>canvas.width*canvas.height)).toBeGreaterThan(2_097_152);\n    expect(await viewPixels(page,false)).toEqual(expected);');
  return {contents:source,loader:"ts",resolveDir:root};
 });
}});
