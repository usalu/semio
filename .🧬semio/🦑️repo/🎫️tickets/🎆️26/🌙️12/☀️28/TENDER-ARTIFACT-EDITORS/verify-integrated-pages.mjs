import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";

const root = new URL("../../../../../../../", import.meta.url);
const require = createRequire(new URL("package.json", root));
const { chromium } = require("playwright");
const inputs = new URL("✏️s/🔌️plugins/📑️tender/🗿️artifacts/🧪️exchange/", root);
const origin = new URL(process.argv[2]);
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const browser = await chromium.launch({ channel: "chrome" });
try {
  for (const [file, model] of [
    ["station.tendering", "gaeb-basic"],
    ["gaeb-basic.x82", "gaeb-basic"],
    ["onorm-basic.onlv", "onorm-basic"],
    ["sia-basic.e1s", "sia-basic"],
  ]) {
    const expected = JSON.parse(await readFile(new URL(model + ".expected.json", inputs), "utf8"));
    const bytes = file.endsWith(".tendering") ? Buffer.from(JSON.stringify(expected)) : await readFile(new URL(file, inputs));
    const context = await browser.newContext({ locale: "en-US" });
    try {
      await context.addInitScript(() => {
        Object.defineProperty(window, "showOpenFilePicker", { value: undefined, configurable: true });
      });
      const page = await context.newPage();
      page.setDefaultTimeout(120000);
      await page.goto(origin.href, { waitUntil: "domcontentloaded" });
      await page.getByRole("menuitem", { name: "File", exact: true }).click();
      const [chooser] = await Promise.all([
        page.waitForEvent("filechooser"),
        page.getByRole("menuitem", { name: "Open file…", exact: true }).click(),
      ]);
      await chooser.setFiles({ name: file, mimeType: "application/octet-stream", buffer: bytes });
      const visible = page.getByText(expected.title, { exact: true }).first();
      await visible.waitFor({ state: "visible" });
      await page.waitForFunction(() => Boolean(localStorage.getItem("semio-local-documents:last")));
      const id = await page.evaluate(() => localStorage.getItem("semio-local-documents:last"));
      await page.reload({ waitUntil: "domcontentloaded" });
      await visible.waitFor({ state: "visible" });
      assert.equal(await page.evaluate(() => localStorage.getItem("semio-local-documents:last")), id);
      console.log(file, "opened and reopened through Semio");
    } finally {
      await context.close();
    }
  }
} finally {
  await browser.close();
}
