import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";

const generated = join(import.meta.dirname, "🗑️generated");
const log = join(generated, process.env.SEMIO_INSPECTOR_TEST_LOG ?? "inspector-final.log");
const port = Number(process.env.SEMIO_INSPECTOR_TEST_PORT ?? 16274);
const origin = new URL(`http://127.0.0.1:${port}`);
const deadline = Date.now() + 240_000;
let address;
while (Date.now() < deadline) {
  const output = await readFile(log, "utf8").catch(() => "");
  address = output.match(new RegExp(`http://(?:localhost|127\\.0\\.0\\.1):${port}/?\\?MCP_INSPECTOR_API_TOKEN=[a-zA-Z0-9_-]+`))?.[0];
  if (address) break;
  await new Promise(resolve => setTimeout(resolve, 750));
}
assert(address, "Inspector did not announce its authenticated URL");
assert.equal((await fetch(origin)).status, 200);
await mkdir(generated, { recursive: true });
const browser = await chromium.launch({ channel: "chrome", headless: true });
try {
  const page = await browser.newPage();
  const response = await page.goto(address, { waitUntil: "domcontentloaded" });
  assert.equal(response?.status(), 200);
  const target = page.getByText("repo", { exact: true });
  await target.first().click({ timeout: 12_000 });
  await page.waitForTimeout(1000);
  if (process.argv.includes("--inspect")) {
    await page.waitForTimeout(3000);
    await writeFile(join(generated, "inspector-web-before.txt"), await page.locator("body").innerText());
    const actions = await page.getByRole("button").evaluateAll(buttons => buttons.map(button =>
      [button.textContent?.trim(), button.getAttribute("aria-label"), button.getAttribute("title")]));
    process.stdout.write(JSON.stringify(actions) + "\n");
  } else {
    const connect = page.getByRole("button", { name: /^connect$/i });
    await connect.first().waitFor({ timeout: 12_000 });
    await connect.first().click();
    const status = page.getByTestId("connection-status");
    await page.waitForFunction(() => document.querySelector('[data-testid="connection-status"]')?.getAttribute("data-status") === "connected", undefined, { timeout: 170_000 });
    assert.equal(await status.getAttribute("data-status"), "connected");
    await writeFile(join(generated, "inspector-web-connected.txt"), await page.locator("body").innerText());
    process.stdout.write("Inspector connected to stdio\n");
  }
} finally {
  await browser.close();
}
