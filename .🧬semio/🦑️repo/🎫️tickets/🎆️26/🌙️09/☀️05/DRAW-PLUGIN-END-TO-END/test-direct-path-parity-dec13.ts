/** 🧪️ Verify real retained-session path compilation and pixel parity in Chromium. */
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { repoCacheDirectory } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts";

const root = import.meta.dir, generated = resolve(root, "🗑️generated");
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
const mounted=process.argv.includes("--mounted-cache");
const manifest=mounted ? await Bun.file(resolve(generated,"editor-composed-direct-path-dec13.json")).json() : undefined;
const staged=(suffix:string)=>Object.entries(manifest ?? {}).find(([path])=>path.endsWith(suffix))?.[1] as {body:string;sha:string} | undefined;
const sessionEntry=staged("/📐️Canvas2dHost/🗂️layers-session/🟦️.ts");
const painterEntry=staged("/📐️Canvas2dHost/🎨️paint/🟦️.ts");
if (mounted && (!sessionEntry || !painterEntry)) throw Error("missing mounted cache sources");
const session = sessionEntry?.body ?? await Bun.file(resolve(generated, "react-static-session-dec13.ts")).text();
const painter = painterEntry?.body ?? await Bun.file(resolve(generated, "react-static-painter-dec13.ts")).text();
if (hash(session) !== (sessionEntry?.sha ?? "d27875ee60a26c2cce92c68a0f904e929a903cb302be9f94a7565df316bf94fd") || hash(painter) !== (painterEntry?.sha ?? "7b75f092c77c4bb04fe7bb0066a54949277d18c705e3c2954dc2b862b1560765")) throw Error("stage hash mismatch");
const deps = await Bun.file(resolve(generated, "editor-peer-frame-deps-dec13.json")).json();
const host = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost");
const modules = new Map<string,string>([[resolve(host,"🗂️layers-session/🟦️.ts"),session],[resolve(host,"🎨️paint/🟦️.ts"),painter]]);
for (const [key,folder,expected] of [["local-select","🎯️local-select","72fcadf2e324599083a3f314fc61c417bb835cf9e808282fb87bbd07ab736e4f"],["layer-paint","🖍️layer-paint","0e9f57d0ec981f73b6af54128027d922435fbf9f6a6ad650296bf56139aeefbc"]]) {
  const body = Buffer.from(deps[key].bytes, "base64"); if (hash(body) !== expected) throw Error("peer hash mismatch"); modules.set(resolve(host,folder,"🟦️.ts"),body.toString());
}
const plugin = {name:"stage",setup(build:any) { build.onResolve({filter:/🎯️local-select/},(args:any)=>({path:resolve(args.resolveDir,args.path)})); build.onLoad({filter:/\.ts$/},(args:any)=>modules.has(args.path)?{contents:modules.get(args.path),loader:"ts"}:undefined); }};
const bundle = await Bun.build({entrypoints:[resolve(root,"direct-path-entry-dec13.ts")],target:"browser",format:"esm",plugins:[plugin],define:{"import.meta.vitest":"undefined"}});
if (!bundle.success || bundle.outputs.length !== 1) throw Error(`bundle: ${bundle.logs.join("; ")}`);
const script = await bundle.outputs[0]!.text();
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(process.cwd(),"tools","ms-playwright");
const require = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const browser = await require("playwright").chromium.launch({headless:true,args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--renderer-process-limit=1"]});
try {
  const page = await browser.newPage({viewport:{width:40,height:28},deviceScaleFactor:1});
  await page.setContent("<!doctype html><html><body></body></html>");
  await page.addScriptTag({content:script,type:"module"});
  const result = await page.evaluate(()=>(window as any).checkDirectPaths());
  if (!result.parity.every(Boolean)) throw Error(JSON.stringify(result));
  console.log(JSON.stringify({chromium:browser.version(),bundleSha256:hash(script),...result}));
} finally { await browser.close(); }
