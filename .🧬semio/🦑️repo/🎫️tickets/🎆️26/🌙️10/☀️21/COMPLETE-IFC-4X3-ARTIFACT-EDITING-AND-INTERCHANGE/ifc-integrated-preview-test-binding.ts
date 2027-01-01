/** \u{1f9ea} Binds exact browser journeys to the integrated IFC package. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {basename,resolve} from "node:path";
import {plugin} from "bun";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const root=import.meta.dirname,site="\u{1f5d1}\uFE0Fgenerated/integrated-auth";
const pin="aebe44c0e5b0b3f59db832694eb536ba074be7cb8ff0768bef6c375395549c48";
assert.equal(resolve(process.env.IFC_POC_TEST_DIR??""),resolve(root,site));
assert.equal(process.env.IFC_POC_TEST_MANIFEST,pin);
await readPinnedStandaloneIfcSite(resolve(root,site),pin);

const files=[
 ["ifc-one-sided-texture-browser.test.ts","7899552fa0e1afe0c33c27218f0e4ccf304fe0ab7e55a5d91b46f4756f651d26","one-side-auth","d3b78bd83291562a6e03fcd50fa8800701330a008fbf0814b882a21ddc836154"],
 ["ifc-authored-solid-app-browser.test.ts","fff109629c7a3912a5f2b4435c53ef9570bdca54b46c88b5a8e6bc50de273ed5","closed-solid-auth","eff324b479be0fb453932b96e09b3373acff727f50626062550e7f4cbf8ad41b"],
 ["ifc-certified-type-app-browser.test.ts","13a3765c2121211da9f37f8e25fe209cb7bed3bfbff42a2c988cb3dab47db8e7","type-solid-auth","e6816c3311d1691c8de26e0175354ef572f3685212aab8b11ed762aa8ddac6c3"],
 ["ifc-r373-signed-browser.test.ts","79d40a3aadb0de0effe2baf695a55dc21641b5ac26fd8dde1300ca9aea725c8f","repeat-portable-auth","97b053b2a090ff9f150721fb2913cb5682a145c2dcfe8707c190eb4b9e7911f4"],
 ["ifc-r373-quarter-turn-browser.test.ts","c34ec96c4776c193770eceb0b84527adb891b73c7abbba7669144aa09487acc4","repeat-portable-auth","97b053b2a090ff9f150721fb2913cb5682a145c2dcfe8707c190eb4b9e7911f4"],
 ["ifc-mixed-editor-browser.test.ts","4e18fcc28c48f6db19f5509ca3b40506fe78090c8b41d968b7f3aeafc043ef84","repeat-cpu4-auth","97b053b2a090ff9f150721fb2913cb5682a145c2dcfe8707c190eb4b9e7911f4"],
] as const;
function once(source:string,before:string,after:string){
 assert.equal(source.split(before).length,2,before);
 return source.replace(before,()=>after);
}
plugin({name:"ifc-integrated-qualified-browser",setup(build){
 build.onLoad({filter:/[/\\]ifc-(?:mixed-editor|one-sided-texture|authored-solid-app|certified-type-app|r373-signed|r373-quarter-turn)-browser[.]test[.]ts$/u},({path})=>{
  const row=files.find(([name])=>name===basename(path));
  if(!row||path!==resolve(root,row[0]))return;
  const [name,sha,oldSite,oldPin]=row;
  const original=readFileSync(path,"utf8");
  assert.equal(new Bun.CryptoHasher("sha256").update(original).digest("hex"),sha);
  let source=once(original,oldPin,pin);
  if(name==="ifc-mixed-editor-browser.test.ts"){
   source=once(source,'const installed=process.env.IFC_REPEAT_INSTALLED_TEST==="1";','const installed=true;');
   source=once(source,'(process.env.IFC_POC_TEST_DIR??"\u{1f5d1}\uFE0Fgenerated/'+oldSite+'")',JSON.stringify(site));
   source=once(source,'viewport:{width:1280,height:900},acceptDownloads:true','viewport:{width:1600,height:1100},deviceScaleFactor:2,acceptDownloads:true');
   source=once(source,'image instanceof ImageData&&image.width===this.canvas.width&&image.height===this.canvas.height&&','image instanceof ImageData&&image.width<=1024&&image.height<=1024&&this.canvas.width*this.canvas.height>2_097_152&&');
   source=once(source,'expect(await viewPixels(page,false)).toEqual(expected);','expect(await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>canvas.width*canvas.height)).toBeGreaterThan(2_097_152);\n    expect(await viewPixels(page,false)).toEqual(expected);');
  }else source=once(source,'\u{1f5d1}\uFE0Fgenerated/'+oldSite,site);
  return {contents:source,loader:"ts",resolveDir:root};
 });
}});
