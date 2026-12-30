import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { chromium, type Page } from "playwright";
import cases from "./pages-smoke.json" with { type: "json" };

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:6042");
assert.equal(origin.hostname, "127.0.0.1");
const browser = await chromium.launch({ channel: existsSync(chromium.executablePath()) ? undefined : "chrome" });
const register = (page: Page) => page.locator('[data-surface-window-kind-id="architect-register"]');
const item = (page: Page, name: string) => register(page).getByRole("button", { name, exact: true });
const saved = (page: Page) => page.locator('[data-semio-browser-documents="saved"]');

try {
  for (const row of cases) {
    const context = await browser.newContext({ locale: row.locale, viewport: { width: 1440, height: 900 } });
    try {
      const first = await context.newPage();
      const second = await context.newPage();
      const failures: string[] = [];
      for (const page of [first, second]) {
        page.setDefaultTimeout(20_000);
        page.on("pageerror", error => failures.push(error.message));
      }
      const rename = async (page: Page, before: string, after: string) => {
        await item(page, before).press("F2");
        const label = row.locale.startsWith("de") ? "Umbenennen" : "Rename";
        const field = register(page).getByRole("textbox", { name: `${label}: ${before}`, exact: true });
        await field.fill(after);
        await field.press("Enter");
        await item(page, after).waitFor();
        await saved(page).waitFor({ state: "attached" });
      };

      await first.goto(new URL("/?example=demo", origin).href);
      await rename(first, row.spaces[0], row.renamedSpace);
      const writer = await first.evaluate(async () => (await navigator.locks.query()).held?.find(lock => lock.name.startsWith("semio-browser-documents:")));
      assert.ok(writer?.name && writer.clientId && writer.mode === "exclusive");
      await second.goto(origin.href);
      await item(second, row.renamedSpace).waitFor();
      const waiting = await second.waitForFunction(async name => (await navigator.locks.query()).pending?.find(lock => lock.name === name), writer.name);
      const follower = await waiting.jsonValue();
      assert.ok(follower?.clientId && follower.clientId !== writer.clientId && follower.mode === "exclusive");
      await second.waitForFunction(async original => (await navigator.locks.query()).held?.some(lock => lock.name === original.name && lock.clientId === original.clientId), writer);

      await first.close();
      await second.waitForFunction(async waiting => {
        const { held, pending } = await navigator.locks.query();
        return held?.some(lock => lock.name === waiting.name && lock.clientId === waiting.clientId)
          && !pending?.some(lock => lock.name === waiting.name && lock.clientId === waiting.clientId);
      }, follower);
      const nextName = row.workbench.importedName;
      await rename(second, row.renamedSpace, nextName);
      await second.reload();
      await item(second, nextName).waitFor();
      await saved(second).waitFor({ state: "attached" });
      assert.deepEqual(failures, []);
      console.log(row.locale, "second tab read the saved edit, took over the exact writer lock, and reopened its edit");
    } finally { await context.close(); }
  }
} finally { await browser.close(); }
