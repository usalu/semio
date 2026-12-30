import { installMeshReadProbe } from "./🧪️mesh-read-probe.ts";
import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
const path = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
const text = readFileSync(path, "utf8");
const start = text.indexOf("const readBlobSliceV1 ="), end = text.indexOf("/** 📏️ A byte extent", start);
assert.ok(start >= 0 && end > start);
const source = text.slice(start, end).replace("export async function readBlobBytesBoundedV1", "async function readBlobBytesBoundedV1");
const code = new Bun.Transpiler({ loader: "ts" }).transformSync(source + "\n(globalThis as any).readBounded = readBlobBytesBoundedV1;", "ts");
const channel = process.env.SEMIO_BROWSER_CHANNEL ?? "chrome";
assert.ok(["chrome", "firefox", "webkit"].includes(channel));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= resolve(".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, firefox, webkit } = await import("playwright");
const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
const engine = channel === "firefox" ? firefox : channel === "webkit" ? webkit : undefined;
const env = { ...process.env };
let firefoxRoot: string | undefined, browser: import("playwright").Browser | undefined;
try {
  if (channel === "firefox" && process.platform === "darwin") {
    await mkdir(generated, { recursive: true });
    firefoxRoot = await mkdtemp(join(generated, "firefox-reader-"));
    env.MOZ_APP_DATA = join(firefoxRoot, "data");
    env.MOZ_LOCAL_APP_DATA = join(firefoxRoot, "cache");
    await Promise.all([mkdir(env.MOZ_APP_DATA), mkdir(env.MOZ_LOCAL_APP_DATA)]);
  }
  browser = engine ? await engine.launch({ env }) : await chromium.launch({ channel });
  const page = await browser.newPage();
  await page.addScriptTag({ content: code });
  const result = await page.evaluate(async () => {
    const read = (globalThis as any).readBounded;
    const input = new Uint8Array(800_000).map((_, i) => i % 251);
    const reports: number[] = [];
    const output = await read(new Blob([input]), { maximumBytes: input.length, chunkBytes: 262144, signal: new AbortController().signal, progress: (done: number, total: number) => reports.push(done / total) });
    const identical = input.every((value, i) => output[i] === value);
    let abortCalls = 0;
    const Native = globalThis.FileReader;
    globalThis.FileReader = class extends Native { abort() { abortCalls++; super.abort(); } };
    const controller = new AbortController();
    const pending = read(new Blob([input]), { maximumBytes: input.length, chunkBytes: 262144, signal: controller.signal, progress: () => {} });
    controller.abort();
    let abortName = "";
    try { await pending; } catch (error) { abortName = (error as Error).name; }
    globalThis.FileReader = Native;
    return { identical, reports, abortCalls, abortName };
  });
  assert.equal(result.identical, true);
  assert.ok(result.reports.some((value: number) => value > 0 && value < 1));
  assert.equal(result.reports.at(-1), 1);
  assert.ok(result.abortCalls > 0); assert.equal(result.abortName, "AbortError");
  await page.evaluate(installMeshReadProbe, "cancel-read.obj");
  const bounded = await page.evaluate(async () => {
    const probe = window.__meshReadProbe;
    const input = new File([new Uint8Array(800_000)], "cancel-read.obj");
    const controller = new AbortController();
    const counts: number[] = [];
    const read = (globalThis as any).readBounded;
    probe.armed = true;
    const finished = read(input, { maximumBytes: input.size, chunkBytes: 262144, signal: controller.signal, progress: (done: number) => counts.push(done) })
      .then(() => "completed", (error: Error) => error.name);
    await new Promise<void>((ready, fail) => {
      const deadline = performance.now() + 2000;
      const inspect = () => {
        if (probe.pending) { ready(); return; }
        if (performance.now() > deadline) { fail(new Error("second read did not start")); return; }
        requestAnimationFrame(inspect);
      };
      inspect();
    });
    probe.resume?.();
    controller.abort();
    return { progress: counts, path: probe.pending, count: probe.count, nativeAbort: probe.nativeAbort, status: await finished };
  });
  assert.deepEqual(bounded, { progress: [0, 262144], path: "reader", count: 2, nativeAbort: true, status: "AbortError" });
  console.log(`${channel} native FileReader: exact bytes, incremental progress, active second chunk aborted by the mounted probe`);
} finally {
  try { await browser?.close(); }
  finally { if (firefoxRoot) await rm(firefoxRoot, { recursive: true, force: true }); }
}
