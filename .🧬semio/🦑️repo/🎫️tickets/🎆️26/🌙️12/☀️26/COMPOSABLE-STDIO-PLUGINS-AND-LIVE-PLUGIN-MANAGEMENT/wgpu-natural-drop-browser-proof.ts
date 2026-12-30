import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { runtimeBundleV1 } from "../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🔬️source/🟦️.ts";
import { launchChromium } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";
const root=fileURLToPath(new URL("../../../../../../../",import.meta.url));
const drop=fileURLToPath(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛬️natural-file-drop/🟦️.ts",import.meta.url));
const bundle=await runtimeBundleV1({root,entrypoints:[drop],target:"browser",format:"esm"});
assert(bundle.success);
assert.equal(bundle.outputs.length,1,"The natural file-drop runtime must bundle as standalone browser JavaScript");
const module=await bundle.outputs[0]!.text();
const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){
  if(new URL(request.url).pathname==="/drop.js")return new Response(module,{headers:{"Content-Type":"text/javascript"}});
  return new Response("<!doctype html><meta charset=utf-8><title>Semio drop proof</title><canvas></canvas>",{headers:{"Content-Type":"text/html","Content-Security-Policy":"style-src 'self'"}});
}});
const executablePath=Bun.argv.find(arg=>arg.startsWith("--browser-executable="))?.slice("--browser-executable=".length);
try{
  const browser=await launchChromium({executablePath});
  try{
    const page=await browser.newPage();
    await page.goto(server.url.href);
    const observed=await page.evaluate(async ()=>{
      const {installNaturalFileDropV1, FILE_DROP_TARGET_ATTRIBUTE}=await import("/drop.js");
      const canvas=document.querySelector("canvas")!;
      const disposeFirst=installNaturalFileDropV1(window,async()=>{});
      const disposeSecond=installNaturalFileDropV1(window,async()=>{});
      const drag=()=>{
        const event=new Event("dragover",{bubbles:true,cancelable:true});
        Object.defineProperty(event,"dataTransfer",{value:{types:["Files"],dropEffect:"none"}});
        canvas.dispatchEvent(event);
        return {marked:canvas.hasAttribute(FILE_DROP_TARGET_ATTRIBUTE),outline:getComputedStyle(canvas).outlineStyle,sheets:document.adoptedStyleSheets.length};
      };
      const both=drag();
      disposeFirst();
      disposeFirst();
      const second=drag();
      disposeSecond();
      return {both,second,released:{marked:canvas.hasAttribute(FILE_DROP_TARGET_ATTRIBUTE),outline:getComputedStyle(canvas).outlineStyle,sheets:document.adoptedStyleSheets.length}};
    });
    const highlight={marked:true,outline:"solid",sheets:1};
    assert.deepEqual(observed,{both:highlight,second:highlight,released:{marked:false,outline:"none",sheets:0}});
    console.log("Standalone browser file-drop JavaScript preserves accessible highlight and its mount lifetime in Chromium "+browser.version());
  }finally{await browser.close();}
}finally{await server.stop(true);}
