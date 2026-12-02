import { strict as assert } from "node:assert";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = fileURLToPath(new URL(".", import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const require = createRequire(join(root, "🏢️semio-tech", "🎡️play", "package.json"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = require("playwright");
const { expect } = require("@playwright/test");
const timeout = 120_000;
const origin = process.env.PLAYWRIGHT_BASE_URL;
assert(origin, "The replay must provide its admitted Play origin");

const browser = await chromium.launch({ args: ["--in-process-gpu", "--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 1000 } });
const faults = [];
page.on("pageerror", error => faults.push(error.message));
page.on("console", message => {
  if (/semantic failure|input #\d+ .*refused|plugin\.internal\.zero-progress/.test(message.text())) {
    faults.push(message.text().split("\n")[0]);
  }
});

try {
  await page.goto(new URL("#en1992", origin).href, { waitUntil: "commit" });
  const shell = page.locator('[data-shell-id="en1992"]');
  await expect(shell).toHaveAttribute("data-shell-ready", "en1992", { timeout });
  const skip = shell.locator('[id="ui.introduction.skip"]');
  if (await skip.isVisible()) await skip.click({ timeout });
  await shell.locator('[id="playground.navbar.fixture"]').click({ timeout });
  await page.getByRole("option", { name: "Failing Under-Reinforced", exact: true }).click({ timeout });
  await shell.getByRole("tab", { name: "Checks", exact: true }).first().click({ timeout });

  const list = shell.locator('[data-tree-window-key="norm-checks.list"]').first();
  await expect(list).toBeVisible({ timeout });
  const check = list.getByText(/Tension–shear interaction/).first();
  for (let screen = 0; screen < 55 && !(await check.isVisible()); screen++) {
    await list.evaluate(element => {
      const scroller = element.closest('[data-slot="scroll-area"]') ?? element.parentElement;
      scroller.scrollBy(0, Math.max(80, scroller.clientHeight * 0.72));
    });
    await page.waitForTimeout(100);
  }
  await check.click({ timeout });
  await shell.getByRole("tab", { name: "Inspection", exact: true }).first().click({ timeout });

  const inspection = shell.locator('[data-ui-node-key="norm-inspection"]');
  const row = key => inspection.locator(`[data-ui-node-key="norm-inspection.check.${key}"], [id="norm-inspection.check.${key}"]`).first();
  const status = row("status");
  const utilization = row("utilization");
  const percentage = async () => {
    const text = await utilization.innerText({ timeout: 5000 });
    const number = text.match(/([\d.,]+)\s*%/)?.[1];
    assert(number, text);
    return Number(number.replaceAll(",", ""));
  };

  await expect(status).toContainText(/Fail/, { timeout });
  const before = await percentage();
  assert(before > 100, "The fixture must start over its interaction limit");
  const remedy = inspection.getByText(/Apply — .*anchor anc-1.*written together/).first();
  await remedy.click({ timeout });
  await expect.poll(percentage, { timeout }).toBeLessThanOrEqual(100);
  const after = await percentage();
  await expect(status).not.toContainText(/Fail/, { timeout });
  await status.click({ timeout });
  await page.keyboard.press("ControlOrMeta+z");
  await expect(status).toContainText(/Fail/, { timeout });
  await expect.poll(percentage, { timeout }).toBe(before);
  assert.deepEqual(faults, []);
  console.log(JSON.stringify({ check: "en1992-4.interaction.anc-1", before, after, undo: await percentage() }));
} catch (error) {
  await page.screenshot({ path: join(ticket, "🗑️generated", "en1992-joint-browser-failure.png") }).catch(() => {});
  console.error(JSON.stringify({ faults, error: String(error) }));
  process.exitCode = 1;
} finally {
  await browser.close();
}
