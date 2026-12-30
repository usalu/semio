/** 📚️ Walks a returning visitor through the document library: import, reload, backup, new document, back to the saved one, and says what each step shows. Usage: bun library-probe.mjs <origin> <model file> <output folder> */
import { join } from "node:path";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
const [origin, model, out] = process.argv.slice(2);
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), args: ["--use-angle=metal", "--ignore-gpu-blocklist"], channel: "chromium" });
const page = await (await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true })).newPage();
let step = "start", number = 0;
page.on("console", message => { if (["warning", "error"].includes(message.type())) console.log(`   [${step}] ${message.text().slice(0, 220)}`); });
page.on("pageerror", error => console.log(`   [${step}] page error ${error.message.slice(0, 200)}`));
page.on("filechooser", chooser => chooser.setFiles(model));
page.on("download", item => console.log(`   [${step}] download ${item.suggestedFilename()}`));
const image = page.locator(".semio-icon-render-host img").first(), mod = process.platform === "darwin" ? "Meta" : "Control";
const act = async (name, run) => {
  step = name;
  const before = await image.getAttribute("src").catch(() => null), started = Date.now();
  try { await run(); } catch (error) { console.log(`   [${step}] ${error.message.split("\n")[0]}`); }
  await page.waitForTimeout(6_000);
  const cover = await page.getByText("Reading your document", { exact: true }).count(), status = await page.getByText(/^(Saving…|Saved in this browser|Not saved.*|Unsaved.*)$/).first().innerText().catch(() => "?");
  console.log(`${name}: cover ${cover}, status "${status}", drawing ${await image.count() ? (await image.getAttribute("src") === before ? "same" : "new") : "none"}`);
  await page.screenshot({ path: join(out, `library-${++number}-${name.replace(/\W+/g, "-")}.png`) });
};
const button = name => page.getByRole("button", { name }).first().click({ timeout: 5_000 });
const visit = () => image.waitFor({ timeout: 60_000 });
await act("first visit", async () => { await page.goto(origin); await visit(); });
await act("import house", () => page.keyboard.press(`${mod}+i`));
await act("reload", async () => { await page.reload(); await visit(); });
const library = async () => {
  await page.getByText("File", { exact: true }).first().click();
  await page.getByText("Documents in this browser…", { exact: true }).first().click({ timeout: 5_000 });
  await page.locator("[data-semio-document-library]").waitFor({ timeout: 5_000 });
};
const shown = async () => console.log("   library:", ((await page.locator("[data-semio-document-library]").allInnerTexts())[0] ?? "closed").replace(/\n+/g, " | ").slice(0, 500), "| pictures:", await page.locator('[data-semio-document-thumbnail="image"]').count());
await act("library", library);
await shown();
await act("new document", () => page.locator('[data-semio-document-library] [data-semio-action="create"]').click({ timeout: 5_000 }));
if (!await page.locator("[data-semio-document-library]").count()) await act("library with two documents", library);
await shown();
await act("open the older document", () => page.locator("[data-semio-document-id]").last().getByRole("button").first().click({ timeout: 5_000 }));
await page.keyboard.press("Escape");
await act("second reload", async () => { await page.reload(); await visit(); });
await browser.close();
