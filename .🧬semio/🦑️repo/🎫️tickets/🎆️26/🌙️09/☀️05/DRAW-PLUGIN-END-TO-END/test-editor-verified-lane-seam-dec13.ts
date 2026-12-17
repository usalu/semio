/** 🌐️ Check native-emitted Viewer lane values in the managed Chromium Canvas session. */
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { repoCacheDirectory } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts";

const ticket = import.meta.dir;
const input = Bun.file(resolve(ticket,"🗑️generated/viewer-pair-raw-input.json"));
const bytes = Buffer.from(await input.arrayBuffer());
if (createHash("sha256").update(bytes).digest("hex") !== "e23f34d05cde8ff67ad53f02af9012e7e8b6410a52b7b51a5b1b8446d8341bed") throw Error("lane input changed");
const hookPath=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🚚️surface-scene-lanes/⚛️receive/🟦️.ts");
const original=await Bun.file(hookPath).text();
if(createHash("sha256").update(original).digest("hex")!=="e71ea4401fb8979bbfb716a163af0351d91da061dfc62f5b6d38f04ab1a767a5") throw Error("hook guard failed");
const old="  const progress = plan ? { received: received.identity === identity ? received.bytes : 0, total: plan.ref.bytes } : undefined;";
const next=`  const verified = new Map<string, { readonly hash: string; readonly bytes: number; readonly identity: string; readonly windowId: string; readonly surfaceKey: string; readonly surfaceId: UiNodeRecord["id"]; readonly store: UiDocumentStore }>();
  if (owner.current.store === store && owner.current.windowId === windowId && owner.current.key === record.key && owner.current.id === record.id && windowId) {
    for (const current of plans) {
      const entry = collected.get(current.bodyKey);
      if (plans.filter(candidate => candidate.bodyKey === current.bodyKey).length !== 1 || declared.filter(ref => ref.lane === current.ref.lane).length !== 1) continue;
      if (entry?.text !== undefined && entry.hash === current.ref.hash && entry.identity === laneIdentity(current)) verified.set(current.bodyKey, { hash: current.ref.hash, bytes: current.ref.bytes, identity: entry.identity, windowId, surfaceKey: record.key, surfaceId: record.id, store });
    }
  }
  const progress = plan ? { received: received.identity === identity ? received.bytes : 0, total: plan.ref.bytes } : undefined;`;
const patched=original.replace("useRef({ store, windowId, key: record.key })", "useRef({ store, windowId, key: record.key, id: record.id })").replace("owner.current.key !== record.key)", "owner.current.key !== record.key || owner.current.id !== record.id)").replace("owner.current = { store, windowId, key: record.key };", "owner.current = { store, windowId, key: record.key, id: record.id };").replace(old,next).replace("  return { texts, progress, failed, incompleteMarkers };","  return { texts, verified, progress, failed, incompleteMarkers };");
if(createHash("sha256").update(patched).digest("hex")!=="0b8998e29dd497b14274e34722039f1050ef152e5eeb11f4678ac2faa84775b3") throw Error("candidate guard failed");
const entryPath=resolve(ticket,"viewer-pair-browser-pages-entry-dec12.ts");
let entry=await Bun.file(entryPath).text();
entry=entry.replace('const enc = new TextEncoder(), prefix = "framework.scene.canvas2d.", windowId = "window", surface = "scene", body = "body";', 'let windowId = "window"; const enc = new TextEncoder(), prefix = "framework.scene.canvas2d.", surface = "scene", body = "body";');
entry=entry.replace('const first=[latest.texts.get(prefix+names[0]),latest.texts.get(prefix+names[1])];','const proof=latest.verified.get(prefix+names[0]); if(!proof || proof.hash!==refs(old)[0].hash || proof.windowId!==windowId || proof.surfaceKey!==surface || proof.store!==store) throw Error("missing verified layers proof"); const first=[latest.texts.get(prefix+names[0]),latest.texts.get(prefix+names[1])];');
entry=entry.replace('if(latest.texts.get(prefix+names[1])===old[1]) throw Error("stale source published");','if(latest.texts.get(prefix+names[1])===old[1] || latest.verified.has(prefix+names[1])) throw Error("stale source published");');
entry=entry.replace('const store:any = {getState:()=>state};','let store:any = {getState:()=>state};');
entry=entry.replace('let layerText=first[0],sourceText=first[1];','windowId="other-window"; render(); await wait(()=>latest?.verified.size===0,"different owner proof refusal"); windowId="window"; store={getState:()=>state}; render(); await wait(()=>latest?.verified.size===0,"different store proof refusal"); let layerText=first[0],sourceText=first[1];');
const plugin={name:"verified-seam",setup(build:any){build.onLoad({filter:/\.ts$/},async(args:any)=>{if(args.path===hookPath)return {contents:patched,loader:"ts"};if(args.path===entryPath)return {contents:entry,loader:"ts"};});}};
const bundle = await Bun.build({entrypoints:[resolve(ticket,"viewer-pair-browser-pages-entry-dec12.ts")],target:"browser",format:"esm",minify:false,plugins:[plugin],define:{"import.meta.vitest":"undefined"},external:["pdfjs-dist/build/pdf.worker.min.mjs?url"]});
if (!bundle.success) throw Error(`bundle failed: ${bundle.logs.join("; ")}`);
const entries = bundle.outputs.filter(output => output.kind === "entry-point");
if (entries.length !== 1) throw Error("unexpected browser entries");
const script = await entries[0]!.text();
if (script.length > 10_000_000) throw Error("bundle exceeds bound");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(process.cwd(),"tools","ms-playwright");
const require = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const { chromium } = require("playwright");
const browser = await chromium.launch({headless:true,args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--renderer-process-limit=1"]});
try {
  const page = await browser.newPage({viewport:{width:64,height:64},deviceScaleFactor:1});
  page.setDefaultTimeout(30_000);
  const errors: string[] = [];
  page.on("pageerror", (error: Error) => errors.push(error.message));
  await page.setContent("<!doctype html><html><body></body></html>");
  await page.addScriptTag({content:script,type:"module"});
  await page.waitForFunction(() => typeof (window as any).probeMountedPages === "function");
  const result = await page.evaluate(async (pair: unknown) => (window as any).probeMountedPages(pair), JSON.parse(bytes.toString("utf8")));
  if (errors.length || JSON.stringify(result.before) !== JSON.stringify([255,0,0,255]) || JSON.stringify(result.after) !== JSON.stringify([0,0,255,255]) || !result.cancelled || !result.staleRejected || result.oldRequest === result.newRequest) throw Error(`browser pixels differ: ${JSON.stringify({result,errors})}`);
  console.log(JSON.stringify({chromium:browser.version(),bundleBytes:Buffer.byteLength(script),inputSha256:createHash("sha256").update(bytes).digest("hex"),...result,verifiedSeam:true,errors}));
} finally {
  await browser.close();
}
