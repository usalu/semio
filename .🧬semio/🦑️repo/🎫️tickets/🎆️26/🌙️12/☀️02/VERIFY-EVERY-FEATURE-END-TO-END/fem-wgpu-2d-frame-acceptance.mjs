import { chromium } from "playwright";
import { chromiumWebGpu } from "./browser-webgpu-launch.mjs";
import { writeFile } from "node:fs/promises";

const browser = await chromium.launch(chromiumWebGpu);
const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 } });
const errors = [];
page.on("pageerror", error => errors.push(error.message));
page.on("console", message => { if (message.type() === "error") errors.push(message.text()); });
try {
  await page.addInitScript(() => {
    localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1");
    const NativeWorker = globalThis.Worker;
    globalThis.semioTestFrameFaults = [];
    globalThis.Worker = class extends NativeWorker {
      constructor(url, options) {
        super(url, options);
        if (options?.name !== "semio-frame-worker") return;
        this.addEventListener("message", ({ data }) => {
          if (data?.kind !== "fault") return;
          const bytes = data.originalFailure?.bytes;
          globalThis.semioTestFrameFaults.push({ code: data.code, detail: data.detail, format: data.originalFailure?.format, bytes: bytes instanceof Uint8Array && bytes.length <= 1_048_576 ? Array.from(bytes) : undefined });
        });
      }
    };
  });
  await page.goto("http://127.0.0.1:6127/?plugin=fem2d", { waitUntil: "domcontentloaded", timeout: 30000 });
  await page.locator("[data-semio-os-ready],[data-semio-os-error]").first().waitFor({ state: "attached", timeout: 90000 });
  const until = Date.now() + 140000;
  while (Date.now() < until && !errors.some(error => /worker-(?:frame|runtime)-failed/u.test(error))) await page.waitForTimeout(1000);
  const result = await page.evaluate(async () => ({ beacon: document.documentElement.dataset, faults: globalThis.semioTestFrameFaults, frame: await window.semioWgpuIntrospection?.dumpFrameStats(), chrome: await window.semioWgpuIntrospection?.dumpChrome() }));
  await writeFile(new URL("./🗑️generated/fem-wgpu-2d-frame-acceptance.json", import.meta.url), JSON.stringify({ errors, ...result }, null, 2));
  console.log(JSON.stringify({ errors, faults: result.faults, beacon: result.beacon }));
} finally { await browser.close(); }
