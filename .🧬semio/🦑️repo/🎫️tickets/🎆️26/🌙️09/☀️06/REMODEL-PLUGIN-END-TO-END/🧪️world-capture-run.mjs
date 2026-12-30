import { build } from "esbuild";
import { chromium } from "@playwright/test";
import { PNG } from "pngjs";
import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { dirname, join, resolve } from "node:path";
const root = dirname(fileURLToPath(import.meta.url)), out = join(root,"🗑️generated/p/world-capture.js");
await build({ entryPoints:[join(root,"🧪️world-capture-browser.ts")], outfile:out, bundle:true, platform:"browser", format:"esm", plugins:[{name:"fixture-unused-adapters",setup(b){
 b.onResolve({filter:/^@semio-tech\/ui-react$/},()=>({path:"vector",namespace:"fixture"}));
 b.onResolve({filter:/🎨️mesh-render\/🟦️\.tsx$/},()=>({path:"hooks",namespace:"fixture"}));
 b.onResolve({filter:/💾️kept-view\/🟦️\.ts$/},()=>({path:"context",namespace:"fixture"}));
 b.onLoad({filter:/.*/,namespace:"fixture"},args=>({contents:args.path==="vector"?"export {Vector2} from \"three\"":args.path==="hooks"?"export const useFrame=()=>{},useThree=()=>{}":"export const KeptViewDocumentContext={}",resolveDir:process.cwd()}));
 }}] });
const browser=await chromium.launch({headless:true});
try {
 const page=await browser.newPage({viewport:{width:320,height:240}}); await page.setContent("<!doctype html><html><body></body></html>");
 await page.addScriptTag({path:out,type:"module"}); await page.waitForFunction(()=>"runCapture" in window,{timeout:10000});
 const data=await page.evaluate(()=>window.runCapture()), png=PNG.sync.read(Buffer.from(data));
 assert.equal(png.width,256); assert.equal(png.height,128);
 let colored=0; for(let i=0;i<png.data.length;i+=4) if(png.data[i]>120&&png.data[i+1]<100&&png.data[i+2]<100&&png.data[i+3]===255) colored++;
 assert.ok(colored>100,`model pixel count ${colored}`); assert.equal(await page.evaluate(()=>window.runStale()),true);
 console.log(JSON.stringify({browser:"chromium",width:png.width,height:png.height,modelPixels:colored,staleRefused:true}));
} finally { await browser.close(); }
