/** 🧪 Captures only actual bilingual ISO selected-box STEP downloads from a coordinated host. */
import { createHash } from "node:crypto";
import { readFile, open } from "node:fs/promises";
import { resolve, dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = process.cwd();
const ticket = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const origin = process.env.PLAYWRIGHT_BASE_URL;
const output = resolve(ticket, "🗑️generated");
if (!origin) throw Error("PLAYWRIGHT_BASE_URL must name the coordinated signed host");
const cases = JSON.parse(await readFile(join(ticket, "iso-step-browser-cases.json"), "utf8"));
const driver = await import(pathToFileURL(resolve(root, "✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🏃️driver/🟦️.ts")).href);
const browser = await driver.normRouteChromiumV1(root).launch({ args: ["--disable-dev-shm-usage"] });
const timeout = 20000;
try {
  for (const entry of cases.locales) {
    const page = await browser.newPage({ locale: entry.locale, acceptDownloads: true, viewport: { width: 1440, height: 1000 } });
    const faults = [];
    page.on("pageerror", error => faults.push(error.message));
    page.on("crash", () => faults.push("renderer crashed"));
    page.on("console", message => { if (message.type() === "error") faults.push(message.text()); });
    try {
      await page.goto(new URL("#iso16757", origin).href, { waitUntil: "commit" });
      const shell = page.locator('[data-shell-id="iso16757"][data-shell-ready]');
      await shell.waitFor({ timeout });
      const skip = shell.locator('[id="ui.introduction.skip"]');
      if (await skip.isVisible()) await skip.click({ timeout });
      const selector = '[data-layered-pane="iso16757"] [id="playground.navbar.fixture"]';
      const picker = page.locator(selector);
      const before = Number(await picker.getAttribute("data-example-commit-sequence")) || 0;
      await picker.click({ timeout });
      await page.getByRole("option", { name: entry.example, exact: true }).click({ timeout });
      await driver.waitForExampleCommit(page, selector, cases.fixture, before);
      const mode = page.locator('[data-layered-pane="iso16757"] [id="playground.navbar.modes.product"]');
      await mode.click({ timeout });
      await mode.and(page.locator('[aria-pressed="true"]')).waitFor({ timeout });
      await shell.locator('[data-ui-node-key="iso16757-symbolic.' + cases.geometry + '"]').getByRole("textbox").waitFor({ timeout });
      const event = page.waitForEvent("download", { timeout }).then(download => ({ download }), error => ({ error }));
      await shell.getByRole("button", { name: entry.action, exact: true }).click({ timeout });
      const result = await event;
      if (result.error) throw result.error;
      const download = result.download;
      if (download.suggestedFilename() !== cases.filename) throw Error("Unexpected download filename");
      const stream = await download.createReadStream();
      if (!stream) throw Error("Download stream unavailable");
      const file = await open(join(output, "iso-step-browser-" + entry.locale + ".step"), "wx");
      const hash = createHash("sha256");
      let size = 0;
      try {
        for await (const chunk of stream) { size += chunk.length; hash.update(chunk); await file.writeFile(chunk); }
      } finally { await file.close(); }
      if (await download.failure()) throw Error("Browser download failed");
      if (!size || faults.length) throw Error(JSON.stringify({ size, faults }));
      console.log(JSON.stringify({ locale: entry.locale, filename: cases.filename, bytes: size, sha256: hash.digest("hex") }));
    } finally { await page.close(); }
  }
} finally { await browser.close(); }
