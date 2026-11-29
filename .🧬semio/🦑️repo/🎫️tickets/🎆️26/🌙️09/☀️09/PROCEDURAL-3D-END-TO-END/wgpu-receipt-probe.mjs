/** 🧾️ Captures the first differing same-worker receipt against the actual served renderer bindings. */
import { chromium } from "playwright";
import { readFile } from "node:fs/promises";

const origin = process.env.SEMIO_PROBE_ORIGIN ?? "http://127.0.0.1:6118";
const url = new URL("/?plugin=generation3d&mode=generate&example=hexagonal-mushroom-column", origin);
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--use-angle=metal"] });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const trace = [];
let report;
const observed = new Promise(resolve => { report = resolve; });
let timeout;

try {
  for (const [file, prefix] of [[process.env.SEMIO_PROBE_WORKER, "/🎞️frame-worker.js/"], [process.env.SEMIO_PROBE_BOOT, "/🚀️boot.js/"]]) {
    if (!file) continue;
    const staged = await readFile(file);
    await page.context().route(url => decodeURIComponent(url.pathname).startsWith(prefix), async route => {
      const response = await route.fetch();
      await route.fulfill({ response, body: staged });
    });
  }
  await page.exposeFunction("recordGpuReceiptProbe", message => {
    trace.push("wgpu-worker " + JSON.stringify(message, (_, value) => typeof value === "bigint" ? String(value) : value));
    if (["fault", "booted"].includes(message.kind)) report();
  });
  await page.addInitScript(() => {
    localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1");
    const Native = globalThis.Worker;
    globalThis.Worker = class extends Native {
      constructor(url, options) {
        super(url, options);
        this.frame = decodeURIComponent(String(url)).includes("frame-worker.js");
        if (this.frame) {
          this.addEventListener("message", event => {
            if (event.data?.kind === "boot-progress") void globalThis.recordGpuReceiptProbe({ kind: "boot-progress", stage: event.data.stage });
            if (["fault", "booted", "closed"].includes(event.data?.kind)) void globalThis.recordGpuReceiptProbe(event.data);
          });
        }
      }
      terminate() {
        if (this.frame) void globalThis.recordGpuReceiptProbe({ kind: "terminated" });
        return super.terminate();
      }
    };
  });
  await page.context().route(/semio-renderer-wgpu-component\.js(?:\?.*)?$/, async route => {
    const response = await route.fetch();
    const body = await response.text();
    await route.fulfill({ response, body: body + `
      const bootstrapStep = BrowserRendererBootstrap.prototype.step;
      BrowserRendererBootstrap.prototype.step = function (...args) {
        try { return bootstrapStep.apply(this, args); }
        catch (error) {
          console.debug("wgpu-bootstrap-trap " + String(error) + "\\n" + error?.stack);
          throw error;
        }
      };
      for (const Native of [BrowserRendererBootstrap, BrowserRendererWorker]) {
        for (const name of ["admitOriginalFrame", "tick", "assetDecodeStep", "acknowledgeOriginalFrameOutput", "closeOriginalFrame", "closeOriginalFrameContext"]) {
          const original = Native.prototype[name];
          if (typeof original !== "function") continue;
          Native.prototype[name] = function (...args) {
            const offset = name === "tick" ? 3 : 0;
            const expected = [args[offset], args[offset + 9], args[offset + 8]].map(String);
            try {
              const value = original.apply(this, args);
              const receipt = [0, 1, 2, 3, 4, 5, 6, 15].map(index => String(this.originalFrameReceiptScalar(index)));
              const matches = expected.every((word, index) => word === receipt[index + 3]);
              if (!matches || !globalThis.__semioReceiptReported) {
                console.debug("wgpu-receipt " + JSON.stringify({ native: Native.name, call: name, expected, receipt, matches, refusal: this.originalFrameReceiptRefusal(), value }));
                globalThis.__semioReceiptReported = true;
              }
              return value;
            } catch (error) {
              console.debug("wgpu-receipt-trap " + JSON.stringify({ native: Native.name, call: name, expected, error: String(error), stack: error?.stack }));
              throw error;
            }
          };
        }
      }
    ` });
  });
  page.on("console", entry => {
    if (/wgpu-receipt|wgpu-bootstrap-trap|wgpu boot stage|renderer fault/.test(entry.text())) trace.push(entry.text());
    if (/wgpu-receipt-trap|"matches":false|wgpu boot stage=ready/.test(entry.text())) report();
  });
  page.on("pageerror", error => {
    trace.push(error.stack ?? String(error));
    if (!error.message.includes("WebSocket closed without opened")) report();
  });
  page.on("request", request => {
    if (/renderer-wgpu-component|frame-worker/.test(request.url())) trace.push(request.url());
  });
  await page.goto(url.href);
  await Promise.race([observed, new Promise(resolve => { timeout = setTimeout(resolve, 20_000); })]);
  await page.waitForTimeout(100);
  console.log(trace.join("\n"));
} finally {
  clearTimeout(timeout);
  await browser.close();
}
