import { resolve, join } from "node:path";
import { mkdir, mkdtemp, rm, rmdir, readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { PNG } from "pngjs";

process.env.PLAYWRIGHT_BROWSERS_PATH ??= resolve(".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, firefox, webkit } = await import("playwright");
const name = process.argv[2] ?? "chromium";
const launcher = ({ chromium, firefox, webkit } as const)[name as "chromium" | "firefox" | "webkit"];
if (!launcher && name !== "firefox-bidi") throw new Error("Unknown browser: " + name);
const entry = fileURLToPath(new URL("./🧪️world-picture-entry.tsx", import.meta.url));
const pdfWorker = Bun.resolveSync("pdfjs-dist/build/pdf.worker.min.mjs", process.cwd());
const plugin = { name: "vite-query", setup(build: any) {
  build.onResolve({ filter: /\?raw$/ }, (args: any) => ({ path: resolve(args.resolveDir, args.path.slice(0, -4)), namespace: "fixture-raw" }));
  build.onLoad({ filter: /.*/, namespace: "fixture-raw" }, async (args: any) => ({ contents: "export default " + JSON.stringify(await Bun.file(args.path).text()), loader: "js" }));
  build.onResolve({ filter: /\?url$/ }, (args: any) => ({ path: Bun.resolveSync(args.path.slice(0, -4), args.resolveDir), namespace: "fixture-url" }));
  build.onLoad({ filter: /.*/, namespace: "fixture-url" }, () => ({ contents: "export default \"/pdf-worker.mjs\"", loader: "js" }));
} };
const bundle = await Bun.build({entrypoints:[entry],target:"browser",format:"esm",minify:true,define:{"import.meta.vitest":"undefined"},plugins:[plugin]});
if (!bundle.success) throw new AggregateError(bundle.logs,"World picture browser fixture did not link");
const capture = name === "firefox-bidi" ? '<script>window.__pictureResults=[];const originalClick=HTMLAnchorElement.prototype.click;HTMLAnchorElement.prototype.click=function(){if(this.href.startsWith("blob:")&&this.download.startsWith("world-")){const name=this.download;fetch(this.href).then(r=>r.blob()).then(blob=>{const reader=new FileReader();reader.onload=()=>window.__pictureResults.push({name,data:reader.result});reader.readAsDataURL(blob)});return}originalClick.call(this)}</script>' : "";
const html = '<!doctype html><html lang="en"><meta charset="utf-8"><style>.semio-world-3d-host{width:100%;height:100%;position:relative}canvas{width:100%;height:100%;display:block}</style><body><div id="root"></div>' + capture + '<script type="module" src="/world.js"></script></body></html>';
const server = Bun.serve({hostname:"127.0.0.1",port:0,fetch(request) {
  const path = new URL(request.url).pathname;
  if (path === "/world.js") return new Response(bundle.outputs[0],{headers:{"content-type":"text/javascript"}});
  if (path === "/pdf-worker.mjs") return new Response(Bun.file(pdfWorker),{headers:{"content-type":"text/javascript"}});
  return new Response(html,{headers:{"content-type":"text/html"}});
}});
const generated = fileURLToPath(new URL("./🗑️generated", import.meta.url));
await mkdir(generated,{recursive:true});
const scratch = await mkdtemp(join(generated,"world-picture-"));
let context;
try {
  if (name === "firefox-bidi") {
    const { firefoxWorldPictureProof } = await import("./🧪️world-picture-firefox.ts");
    await firefoxWorldPictureProof(server.url.href, scratch);
  } else {
  const profile = join(scratch,"profile");
  await mkdir(profile);
  context = await launcher.launchPersistentContext(profile,{headless:true,acceptDownloads:true,downloadsPath:scratch,viewport:{width:800,height:700},...(name === "chromium" ? {args:["--use-gl=angle","--use-angle=swiftshader","--enable-webgl","--enable-unsafe-swiftshader"]} : {})});
  const page = await context.newPage();
  const errors: string[] = [];
  page.on("pageerror",error => errors.push(error.message));
  page.on("console",message => { if(message.type()==="error") errors.push(message.text()); });
  await page.goto(server.url.href,{waitUntil:"domcontentloaded"});
  await page.locator(".semio-world-3d-host canvas").waitFor({state:"visible",timeout:30000});
  for (const [id, transparent] of [["opaque",false],["transparent",true]] as const) {
    let download;
    try { [download] = await Promise.all([page.waitForEvent("download",{timeout:10000}),page.locator("#"+id).click()]); }
    catch (error) { console.error("fixture state", JSON.stringify({ errors, body: await page.locator("body").innerText(), canvases: await page.locator("canvas").count() })); throw error; }
    const path = join(scratch,id+".png");
    await download.saveAs(path);
    const png = PNG.sync.read(await readFile(path));
    assert.equal(png.width,transparent ? 128 : 640);
    assert.equal(png.height,transparent ? 96 : 480);
    const alpha = new Set<number>();
    const colors = new Set<string>();
    for(let i=0;i<png.data.length;i+=4){alpha.add(png.data[i+3]!);colors.add(png.data[i]+","+png.data[i+1]+","+png.data[i+2]+","+png.data[i+3]);}
    assert.ok(colors.size>1,"scene must contain rendered geometry");
    if (transparent) { assert.ok(alpha.has(0),"transparent background missing"); assert.ok([...alpha].some(value=>value>0),"foreground missing"); }
    else {
      assert.deepEqual([...alpha],[255]);
      const screen = PNG.sync.read(await page.locator(".semio-world-3d-host canvas").screenshot());
      const samples = [[100,100],[320,240],[540,380]].map(([x,y]) => {
        const a = (y! * png.width + x!) * 4;
        const sx = Math.min(screen.width - 1, Math.floor((x! + 0.5) * screen.width / png.width));
        const sy = Math.min(screen.height - 1, Math.floor((y! + 0.5) * screen.height / png.height));
        const b = (sy * screen.width + sx) * 4;
        return { picture:[...png.data.subarray(a,a+3)], screen:[...screen.data.subarray(b,b+3)] };
      });
      console.log("opaque view samples",JSON.stringify(samples));
      for (const sample of samples) for (let channel = 0; channel < 3; channel++) assert.ok(Math.abs(sample.picture[channel]! - sample.screen[channel]!) <= 4, "PNG differs from live rendered view");
    }
    console.log(JSON.stringify({fixture:"synthetic World3dHost",browser:name,id,filename:download.suggestedFilename(),width:png.width,height:png.height,alphaValues:alpha.size,colors:colors.size}));
  }
  assert.deepEqual(errors,[]);
  }
} finally {
  await context?.close();
  server.stop(true);
  await rm(scratch,{recursive:true,force:true});
  await rmdir(generated).catch(()=>undefined);
}
