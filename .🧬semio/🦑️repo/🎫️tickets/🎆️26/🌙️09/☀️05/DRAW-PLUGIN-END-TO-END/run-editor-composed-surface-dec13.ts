/** 🔬 Exercise verified frame delivery through the actual retained React surface bridge. */
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { repoCacheDirectory } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts";

const ticket=import.meta.dir;
const read=(name:string)=>Bun.file(resolve(ticket,name));
const sha=(body:string|Uint8Array)=>createHash("sha256").update(body).digest("hex");
const stages=await read("🗑️generated/draw-editor-composed-surface-dec13.json").json();
const dependencies=await read("🗑️generated/editor-composed-surface-dependencies-dec13.json").json();
const moduleBodies = new Map<string,string>();
const canvas = process.argv.includes("--canvas");
const parity = process.argv.includes("--cross-parity");
const mountedCache = parity || process.argv.includes("--mounted-static-path-cache");
const sharedParser = mountedCache || process.argv.includes("--shared-frame-parser");
const canvasModules = canvas ? await read(parity ? "🗑️generated/editor-composed-frame-validation-parity-dec13.json" : mountedCache ? "🗑️generated/editor-composed-mounted-static-path-cache-dec13.json" : sharedParser ? "🗑️generated/editor-composed-shared-frame-parser-dec13.json" : process.argv.includes("--sparse") ? "🗑️generated/editor-composed-sparse-canvas-session-dec13.json" : "🗑️generated/editor-composed-canvas-session-dec13.json").json() : {};
for (const source of [dependencies,stages,canvasModules]) {
  for (const [path,entry] of Object.entries(source) as [string,{sha:string;body:string}][]) {
    if (sha(entry.body)!==entry.sha) throw Error(`unverified staged module ${path}`);
    moduleBodies.set(resolve(path),entry.body);
  }
}
if (process.argv.includes("--canvas-utility-input")) {
  if (!parity || !canvas) throw Error("the utility input candidate requires the composed Canvas frame");
  const candidate = await read("🗑️generated/browser-canvas-utility-input-dec13.json").json();
  const path = resolve(candidate.path);
  const base = moduleBodies.get(path);
  if (base === undefined || sha(base) !== candidate.base || sha(candidate.body) !== candidate.sha) throw Error("utility input stage guard failed");
  moduleBodies.set(path, candidate.body);
}
const entry=resolve(ticket,canvas?"editor-composed-canvas-entry-dec13.ts":"editor-composed-surface-entry-dec13.ts");
const bundle=await Bun.build({entrypoints:[entry],target:"browser",format:"esm",minify:false,define:{"import.meta.vitest":"undefined"},external:["pdfjs-dist/build/pdf.worker.min.mjs?url"],
  plugins:[{name:"captured-composed-surface",setup(build){
    build.onResolve({filter:/🎯️local-select/u},args => {
      const path=resolve(args.resolveDir,args.path);
      if(moduleBodies.has(path))return {path};
    });
    build.onLoad({filter:/\.(ts|tsx)$/u},args=>{
      const content=moduleBodies.get(args.path);
      return content===undefined?undefined:{contents:content,loader:args.path.endsWith(".tsx")?"tsx":"ts"};
    });
  }}],
});
if(!bundle.success)throw Error(bundle.logs.join("\n"));
const main=bundle.outputs.filter(output=>output.kind==="entry-point");
if(main.length!==1)throw Error("unexpected browser bundle");
const script=await main[0]!.text();
if(script.length>10_000_000)throw Error("bundle exceeds fixture bound");
const pairOption=process.argv.find(arg=>arg.startsWith("--pair="))?.slice("--pair=".length);
const [pairName,pairGuard]=pairOption?.split(",") ?? ["viewer-pair-raw-input.json","e23f34d05cde8ff67ad53f02af9012e7e8b6410a52b7b51a5b1b8446d8341bed"];
if(!pairName || !/^[a-z0-9][a-z0-9-]*\.json$/u.test(pairName) || !pairGuard || !/^[0-9a-f]{64}$/u.test(pairGuard))throw Error("invalid pair fixture guard");
const rawInput=await read(`🗑️generated/${pairName}`).text();
if(sha(rawInput)!==pairGuard)throw Error("mounted pair fixture changed");
const frameInput=await read("canvas-gesture-frame-cases-dec13.json").json();
const raw=JSON.parse(rawInput);
if (raw.commandReceiptSha256!==undefined) {
  const receipt=await read("🗑️generated/editor-native-node-command-receipt-dec13.json").text();
  if (sha(receipt)!==raw.commandReceiptSha256) throw Error("cached Editor command receipt mismatch");
}

process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(process.cwd(),"tools","ms-playwright");
const require=createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const browser=await require("playwright").chromium.launch({headless:true,executablePath:process.env.DRAW_ORACLE_CHROMIUM,args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--renderer-process-limit=1"]});
try {
  const page=await browser.newPage({viewport:{width:96,height:96},deviceScaleFactor:1});
  const errors:string[]=[];
  page.on("pageerror",(error:Error)=>errors.push(error.stack ?? error.message));
  page.on("console",(message:any)=>{ if(message.type()==="error") errors.push(message.text()); });
  await page.setContent("<!doctype html><html><body></body></html>");
  await page.addScriptTag({content:script,type:"module"});
  try {
    await page.waitForFunction(()=>typeof(window as any).probeComposedSurface==="function",{timeout:10000});
    const pending=page.evaluate(input=>(window as any).probeComposedSurface(input),{raw,frame:frameInput.cases[0].frame});
    const captureCubicGesture = process.argv.includes("--capture-cubic-gesture");
    const cubicGesture = captureCubicGesture || process.argv.includes("--replay-cubic-gesture");
    if (canvas) {
      await Promise.race([page.waitForFunction(()=>!!(window as any).editorPointerProbe,undefined,{timeout:15000}),
        pending.then(()=>{throw Error("pointer fixture finished too early");})]);
      if (process.env.DRAW_EDITOR_POINTER_TRACE) {
        await page.evaluate(() => {
          const trace: unknown[] = [];
          (window as any).editorDomPointerTrace = trace;
          for (const type of ["pointerdown", "gotpointercapture", "pointermove", "pointerup", "pointercancel", "lostpointercapture", "mousedown", "mousemove", "mouseup"]) {
            document.addEventListener(type, raw => {
              const event = raw as PointerEvent;
              const target = event.target as Element;
              trace.push({ type, target: target.tagName, x: event.clientX, y: event.clientY,
                pointer: event.pointerId, buttons: event.buttons,
                captured: target.hasPointerCapture?.(event.pointerId), hit: document.elementFromPoint(event.clientX, event.clientY)?.tagName });
            }, true);
          }
        });
      }
      const rect=await page.locator("canvas").boundingBox();
      if(!rect)throw Error("Canvas pointer target missing");
      const [x,y]=cubicGesture ? [rect.x+24,rect.y+33] : [rect.x+35,rect.y+36];
      const [dx,dy]=cubicGesture ? [20,10] : [6,4];
      await page.mouse.move(x,y); await page.mouse.down(); await page.mouse.move(x+dx,y+dy,{steps:2}); await page.mouse.up();
      await page.waitForFunction(()=>(window as any).editorPointerProbe.calls.some((item:any)=>item.action==="canvasPointerUp"),undefined,{timeout:4000});
      await page.mouse.move(x,y); await page.mouse.down(); await page.mouse.move(x+4,y+3);
      await page.locator("canvas").dispatchEvent("pointercancel",{pointerId:1,pointerType:"mouse",bubbles:true,clientX:x+4,clientY:y+3});
      await page.mouse.up();
      await page.waitForFunction(()=>(window as any).editorPointerProbe.calls.some((item:any)=>item.action==="canvasPointerUp" && item.args.cancelled),undefined,{timeout:4000});
      await page.mouse.move(x,y); await page.mouse.down(); await page.mouse.move(x+2,y+2);
      await page.locator("canvas").evaluate(canvas => {
        if(!canvas.hasPointerCapture(1))throw Error("expected capture before external release");
        canvas.releasePointerCapture(1);
      });
      await page.mouse.move(x+3,y+3);
      await page.waitForFunction(()=>(window as any).editorPointerProbe.calls.filter((item:any)=>item.action==="canvasPointerUp" && item.args.cancelled).length===2,undefined,{timeout:4000});
      await page.mouse.up();
      if (captureCubicGesture) {
        const captured=await page.evaluate(()=>{
          const calls=(window as any).editorPointerProbe.calls as any[];
          const start=calls.findIndex(row=>row.action==="canvasPointerDown");
          const end=calls.findIndex((row,index)=>index>start && row.action==="canvasPointerUp");
          return calls.slice(start,end+1).map(({action,args})=>({action,x:args.x,y:args.y,width:args.width,height:args.height,
            world:[args.worldX,args.worldY],cancelled:args.cancelled ?? false}));
        });
        if (captured.length!==4 || captured[0].action!=="canvasPointerDown" ||
            captured[3].action!=="canvasPointerUp" || captured[3].cancelled) throw Error("invalid cubic pointer sequence");
        await Bun.write(resolve(ticket,"🗑️generated/editor-cubic-browser-pointer-dec13.json"),JSON.stringify(captured)+"\n");
      }
      await page.evaluate(()=>{(window as any).editorPointerProbe.complete();});
    }
    const result=await pending;
    if (mountedCache && (result.restoredPathCompiles>1 || result.editedPathCompiles!==1)) {
      throw Error(`expected at most one restored and one edited Path2D, got ${result.restoredPathCompiles} baseline and ${result.editedPathCompiles} edited`);
    }
    if (sharedParser && result.sparseParses!==2) throw Error(`expected two sparse frame parses across the browser pipeline, got ${result.sparseParses}`);
    if (canvas) {
      const start = cubicGesture ? [-8,1] : [3,4];
      const end = cubicGesture ? [12,11] : [9,8];
      const cancelled = cubicGesture ? [-4,4] : [7,7];
      const lost = cubicGesture ? [-6,3] : [5,6];
      const expected = [
        [{ name:"canvasPointerDown", world:start, cancelled:false }, { name:"canvasPointerUp", world:end, cancelled:false }],
        [{ name:"canvasPointerDown", world:start, cancelled:false }, { name:"canvasPointerUp", world:cancelled, cancelled:true }],
        [{ name:"canvasPointerDown", world:start, cancelled:false }, { name:"canvasPointerUp", world:lost, cancelled:true }],
      ];
      const terminal=result.pointer.filter((item:any)=>item.name!=="canvasPointerMove");
      if(JSON.stringify(terminal)!==JSON.stringify(expected.flat().map(({name,world,cancelled})=>({name,cancelled,world})))
        || !result.pointer.some((item:any)=>item.name==="canvasPointerMove"))throw Error("unexpected pointer lifecycle: "+JSON.stringify(result.pointer));
    }
    if(errors.length)throw Error(errors.join("\n"));
    console.log(JSON.stringify({chromium:browser.version(),bundle:sha(script),modules:moduleBodies.size,pair:pairGuard,result}));
  } catch (error) {
    const pointer = canvas ? await page.evaluate(() => (window as any).editorPointerProbe?.calls ?? []) : [];
    if (canvas && process.env.DRAW_EDITOR_POINTER_TRACE) {
      console.log(JSON.stringify(await page.evaluate(() => (window as any).editorDomPointerTrace ?? [])));
    }
    throw Error(`${error} browser errors ${JSON.stringify(errors)} pointer trace ${JSON.stringify(pointer.slice(-16))}`);
  }
} finally { await browser.close(); }
