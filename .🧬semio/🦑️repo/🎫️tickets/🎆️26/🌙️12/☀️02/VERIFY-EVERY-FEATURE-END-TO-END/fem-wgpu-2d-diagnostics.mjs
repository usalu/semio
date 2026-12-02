import { chromium } from "playwright";
import { chromiumWebGpu } from "./browser-webgpu-launch.mjs";
import { writeFile } from "node:fs/promises";
const browser = await chromium.launch(chromiumWebGpu);
const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 } });
const result = { failed: [], responses: [], console: [], workers: [] };
const url = new URL(process.argv[2] ?? "http://127.0.0.1:6127/?plugin=fem2d");
if (!["localhost", "127.0.0.1", "[::1]"].includes(url.hostname)) throw new Error("Provide a loopback FEM host");
const observeMs = Number(process.env.FEM_WGPU_OBSERVE_MS ?? 30000);
if (!Number.isSafeInteger(observeMs) || observeMs < 1 || observeMs > 180000) throw new Error("Provide a bounded observation time");
const outputName = `fem-wgpu-2d-diagnostics-${url.port}-${observeMs}.json`;
const started = new WeakSet();
page.context().on("response", response => { started.add(response.request()); if (response.status() >= 400) result.responses.push({ url: response.url(), status: response.status() }); });
page.context().on("requestfailed", request => result.failed.push({ url: request.url(), type: request.resourceType(), responseStarted: started.has(request), error: request.failure()?.errorText }));
page.context().on("console", message => { if (["error", "warning"].includes(message.type()) || /trace|worker|boot|asset|plugin/i.test(message.text())) result.console.push({ type: message.type(), text: message.text().slice(0, 2000) }); });
page.on("pageerror", error => result.console.push({ type: "pageerror", text: error.message }));
page.on("worker", worker => { result.workers.push(worker.url()); worker.on("close", () => result.workers.push("closed:" + worker.url())); });
try {
  await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
  await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 30000 });
  await page.locator("[data-semio-os-ready],[data-semio-os-error]").first().waitFor({ state: "attached", timeout: 90000 });
  await page.waitForTimeout(observeMs);
  result.state = await page.evaluate(async () => ({ beacon: document.documentElement.dataset, frame: await window.semioWgpuIntrospection?.dumpFrameStats(), chrome: await window.semioWgpuIntrospection?.dumpChrome() }));
} catch (error) { result.failure = String(error); }
finally { await writeFile(new URL("./🗑️generated/" + outputName, import.meta.url), JSON.stringify(result, null, 2)); await browser.close(); }
console.log(JSON.stringify({ failed: result.failed, responses: result.responses, failure: result.failure, state: result.state }));
