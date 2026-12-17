/** 🌐️ Check native-emitted Viewer lane values in the managed Chromium Canvas session. */
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { repoCacheDirectory } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts";

const ticket = import.meta.dir;
const input = Bun.file(resolve(ticket,"🗑️generated/viewer-pair-raw-input.json"));
const bytes = Buffer.from(await input.arrayBuffer());
if (createHash("sha256").update(bytes).digest("hex") !== "e23f34d05cde8ff67ad53f02af9012e7e8b6410a52b7b51a5b1b8446d8341bed") throw Error("lane input changed");
const bundle = await Bun.build({entrypoints:[resolve(ticket,"viewer-pair-browser-pages-entry-dec12.ts")],target:"browser",format:"esm",minify:false,define:{"import.meta.vitest":"undefined"},external:["pdfjs-dist/build/pdf.worker.min.mjs?url"]});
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
  console.log(JSON.stringify({chromium:browser.version(),bundleBytes:Buffer.byteLength(script),inputSha256:createHash("sha256").update(bytes).digest("hex"),...result,errors}));
} finally {
  await browser.close();
}
