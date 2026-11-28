import { join } from "node:path";
import { chromium, root, session, out, clickUncovered } from "./journey-kit.ts";
import { mkdir } from "node:fs/promises";

/** 🛑️ Starts the thesis open, opens the shell Tasks panel while it runs, presses Cancel on the documentTransfer row and prints the notice and the page rows.
 * Usage: `bun probe-large-cancel.ts [en-US|de-DE]` from the workspace root. */
const thesis = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🖼️assets/🎓️bachelor-thesis/🎓️bachelor-thesis.pdf");
await mkdir(out, { recursive: true });
const locale = (process.argv[2] ?? "en-US") as "en-US" | "de-DE";
const browser = await chromium.launch();
const s = await session(browser, locale, `cancel-${locale}`);
const { page } = s;
const before = (await s.pageRows()).slice(0, 3);
const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 30_000 }), s.press("openArtifactFile")]);
await chooser.setFiles(thesis);
const started = Date.now();
await page.locator('[id="os.task-manager"]').first().click({ timeout: 10_000 }).catch(error => console.log("panel click failed", String(error).slice(0, 120)));
const cancel = page.locator('[data-semio-task-manager-cancel^="documentTransfer:"]').first();
let seen = false;
for (const deadline = Date.now() + 20_000; !seen && Date.now() < deadline; await page.waitForTimeout(100)) seen = (await cancel.count()) > 0;
console.log("cancel row seen", seen, "after ms", Date.now() - started, "label", seen ? await cancel.getAttribute("aria-label") : null);
await s.shot(`cancel-${locale}-running`);
if (seen) await cancel.click({ timeout: 5_000 }).catch(error => console.log("cancel click failed", String(error).slice(0, 160)));
let notice = "none";
for (const deadline = Date.now() + 60_000; notice === "none" && Date.now() < deadline; await page.waitForTimeout(250)) notice = (await (async () => (await page.evaluate(() => [...((window as unknown as { __journeyNotices?: string[] }).__journeyNotices ?? [])])).find(line => /^shell\.documentTransfer\./u.test(line)) ?? "none")());
console.log("notice", notice, "after ms", Date.now() - started);
console.log("rows before", JSON.stringify(before), "after", JSON.stringify((await s.pageRows()).slice(0, 3)));
console.log("faults", JSON.stringify(s.faults.slice(0, 4)));
await s.shot(`cancel-${locale}-done`);
await browser.close();
