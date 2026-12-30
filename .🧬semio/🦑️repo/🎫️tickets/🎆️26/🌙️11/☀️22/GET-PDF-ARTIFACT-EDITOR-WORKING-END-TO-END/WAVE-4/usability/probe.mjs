// 🔬️ Boots the served site once and prints what the empty state depends on: node probe.mjs
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
const here = fileURLToPath(new URL(".", import.meta.url));
process.env.PLAYWRIGHT_BROWSERS_PATH = join(resolve(here, "../../../../../../../../.."), ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = await import("playwright");
const browser = await chromium.launch();
try {
  const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 } });
  await page.goto(process.env.PDF_PANE_URL);
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady !== undefined, null, { timeout: 240_000 });
  const state = async label => console.log(label, JSON.stringify(await page.evaluate(() => ({ empty: !!document.querySelector("[data-semio-empty-document]"), ready: !!document.querySelector("[data-semio-os-ready]"), title: document.title, used: Object.keys(localStorage).filter(key => key.startsWith("semio.shell.")), history: document.querySelector("[data-history-json]")?.getAttribute("data-history-json").slice(0, 90) }))));
  await page.waitForTimeout(3000);
  await state("boot");
  const chooser = page.waitForEvent("filechooser");
  await page.locator('[id="framework.document.open"]').click();
  await (await chooser).setFiles(join(here, "../../../../../../../../..", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf"));
  await page.waitForTimeout(8000);
  await state("opened");
  await page.locator('[id="framework.document.new"]').click();
  await page.waitForTimeout(8000);
  await state("new");
  await page.screenshot({ path: join(here, "../../🗑️generated/usability/probe.png") });
} finally { await browser.close(); }
