import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { chromium } from "playwright";

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:6086/");
assert.equal(origin.hostname, "127.0.0.1");
const output = new URL("./🗑️generated/fem2d-issued-react-solve.json", import.meta.url);
const issued = "ab5449a29bb1148e044108270549516367b2ba755b08ae8d8bb5c5c4482d569c";
const receiptRoute = "/🔌️plugin-modules/🏗️fem/🧾️receipt.json";
const browser = await chromium.launch();
const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 } });
const evidence = { origin: origin.href, errors: [], failedRequests: [], modules: [], caption: null };
try {
  const start = performance.now();
  page.on("pageerror", error => evidence.errors.push(error.message));
  page.on("requestfailed", request => evidence.failedRequests.push({ path: new URL(request.url()).pathname, error: request.failure()?.errorText }));
  page.on("response", response => {
    const path = decodeURI(new URL(response.url()).pathname);
    if (/\/🏗️fem\/.*\.(?:wasm|mjs|js)$/u.test(path)) evidence.modules.push({ path, status: response.status() });
    if (response.status() >= 400) evidence.failedRequests.push({ path, status: response.status() });
  });
  const response = await page.request.get(new URL(receiptRoute, origin).href);
  assert.equal(response.status(), 200);
  assert.ok((await response.text()).includes(issued), "React host publishes the same issued FEM package as WGPU");
  evidence.issued = issued;
  await page.goto(origin.href, { waitUntil: "domcontentloaded" });
  const caption = page.getByText(/^Converged\s*·.*Residual/u).first();
  const bootError = page.locator("html[data-semio-os-error]");
  await caption.or(bootError).first().waitFor({ timeout: 120000 });
  assert.equal(await bootError.count(), 0, (await bootError.getAttribute("data-semio-os-error", { timeout: 100 }).catch(() => undefined)) ?? undefined);
  evidence.caption = await caption.textContent();
  evidence.elapsedMs = Math.round(performance.now() - start);
  assert.ok(evidence.modules.some(({ path, status }) => path.endsWith(".wasm") && status === 200));
  assert.deepEqual(evidence.errors, []);
} finally {
  if (!evidence.caption) evidence.lastText = await page.locator("body").innerText({ timeout: 5000 }).catch(() => "");
  await writeFile(output, JSON.stringify(evidence, null, 2));
  console.log(JSON.stringify({ issued: evidence.issued, caption: evidence.caption, elapsedMs: evidence.elapsedMs }));
  await browser.close();
}
