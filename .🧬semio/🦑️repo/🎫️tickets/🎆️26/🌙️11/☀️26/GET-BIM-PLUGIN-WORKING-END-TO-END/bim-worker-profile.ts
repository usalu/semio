import { mkdir, writeFile } from "node:fs/promises";
import { resolve, join } from "node:path";
import { pathToFileURL } from "node:url";

const load = (name: string) => import(pathToFileURL(resolve(name)).href);
const { repoPlaywrightBrowsersPath } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts");
process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(process.cwd());
const { browserLaunchOptionsV1, launchBrowserV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts");
const output = join(import.meta.dirname, "🗑️generated");
const url = process.env.BIM_SMOKE_URL ?? "http://127.0.0.1:6302/?example=house";
const delay = Number(process.env.BIM_PROFILE_DELAY ?? 12000);
await mkdir(output, { recursive: true });

const browser = await launchBrowserV1(browserLaunchOptionsV1());
try {
  const page = await browser.newPage();
  const cdp = await browser.newBrowserCDPSession();
  const complete = new Promise<{ stream?: string }>(resolveTrace => cdp.once("Tracing.tracingComplete", resolveTrace));
  const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
  if (!response?.ok()) throw Error(`Navigation returned ${response?.status()}`);
  await page.waitForTimeout(delay);
  const before = await page.evaluate(() => ({ canvases: document.querySelectorAll("canvas").length, text: document.body.innerText.slice(0, 800) }));
  console.log(JSON.stringify({ before, workers: page.workers().map(worker => worker.url()) }));
  await cdp.send("Tracing.start", { categories: "disabled-by-default-v8.cpu_profiler,disabled-by-default-v8.cpu_profiler.hires", transferMode: "ReturnAsStream", streamFormat: "json" });
  await page.waitForTimeout(5000);
  await cdp.send("Tracing.end");
  const { stream } = await complete;
  if (!stream) throw Error("No browser trace stream");
  const chunks: string[] = [];
  for (;;) {
    const read = await cdp.send("IO.read", { handle: stream, size: 4 << 20 });
    chunks.push(read.base64Encoded ? Buffer.from(read.data, "base64").toString("utf8") : read.data);
    if (read.eof) break;
  }
  await cdp.send("IO.close", { handle: stream });
  const trace = chunks.join("");
  const label = new URL(url).searchParams.get("example") ?? "house";
  await writeFile(join(output, `bim-worker-profile-${label}.json`), trace);
  const events = JSON.parse(trace).traceEvents;
  const profiles = events.filter(event => event.name === "ProfileChunk");
  const wasm = profiles.flatMap(event => (event.args.data.cpuProfile?.nodes ?? []).filter(node => /wasm/i.test(node.callFrame?.url ?? "")).map(node => node.callFrame.functionName));
  console.log(JSON.stringify({ events: events.length, profiles: profiles.length, wasmFrames: wasm.length, frameExamples: [...new Set(wasm)].slice(0, 12) }));
} finally {
  await browser.close();
}
