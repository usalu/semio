/** 🔍️ The Properties panel with nothing, a wall, a door, a view and many elements selected: rows, sections, editable fields, scroll reach and a picture of each. usage: BASE=url bun probe-properties-1228.mjs <folder> [en|de] */
import { createRequire } from "node:module";
import { createDriver } from "../bim-editor-driver.ts";
const { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
const [out, language = "en"] = process.argv.slice(2), base = (process.env.BASE ?? "http://127.0.0.1:6342/").replace(/\/$/, "");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 }, locale: language === "de" ? "de-DE" : "en-GB" });
page.on("console", (m) => m.type() === "error" && console.log(`console ${m.text().slice(0, 300)}`));
const driver = createDriver(page, base, out, language); page.setDefaultTimeout(10000);
await page.goto(`${base}/`); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(8000);
const rows = () => page.evaluate(() => [...document.querySelectorAll('[role=treeitem]')].filter((r) => /bim-properties/.test(`${r.id} ${r.getAttribute("data-ui-node-key")}`)).map((r) => { const field = r.querySelector("input, [role=combobox], textarea, [role=switch], [role=checkbox]"); return `${(r.id || r.getAttribute("data-ui-node-key")).split("bim-properties.")[1]}${r.getAttribute("aria-expanded") ? `[${r.getAttribute("aria-expanded")}]` : ""}${field && field.closest('[role=treeitem]') === r ? (field.disabled || field.readOnly ? " (ro)" : " (edit)") : ""}: ${r.innerText.split("\n").slice(0, 2).join(" = ").slice(0, 60)}`; }));
const show = async (name) => {
  await driver.properties(); await page.waitForTimeout(2500);
  const list = await rows();
  console.log(`== ${name}: ${list.length} rows, fault ${await page.getByText(/This view could not be drawn|Diese Ansicht/).count()}\n${list.join(" | ")}`);
  await page.screenshot({ path: `${out}/${name}.png` });
};
const sections = async (name) => {
  for (const title of language === "de" ? ["Ansichtsfilter", "Zeichnungsstile"] : ["View filters", "Drawing styles"]) {
    const header = page.getByText(title, { exact: true }).last();
    if (!(await header.count())) { console.log(`no section ${title}`); continue; }
    await header.scrollIntoViewIfNeeded(); await header.click(); await page.waitForTimeout(2500);
    console.log(`section ${title} opened: rows ${JSON.stringify((await rows()).filter((r) => /filter|style/iu.test(r)))}, fault ${await page.getByText(/This view could not be drawn|Diese Ansicht/).count()}`);
    await header.scrollIntoViewIfNeeded(); await page.screenshot({ path: `${out}/${name}-${title.replace(/ /g, "-")}.png` });
  }
};
/** 🖱️ Scrolls the panel to its end with the wheel and lists what became reachable. */
const scroll = async (name) => {
  const first = page.locator('[role=treeitem][id*="bim-properties"], [role=treeitem][data-ui-node-key*="bim-properties"]').first();
  if (!(await first.count())) return;
  const box = await first.boundingBox(); if (!box) return;
  const seen = new Set(await rows());
  await page.mouse.move(box.x + 40, box.y + 60);
  for (let turn = 0; turn < 40; turn += 1) { await page.mouse.wheel(0, 400); await page.waitForTimeout(250); for (const row of await rows()) seen.add(row); }
  await page.screenshot({ path: `${out}/${name}-end.png` });
  const all = await rows();
  console.log(`${name} after scrolling: ${seen.size} distinct rows, last ${JSON.stringify(all.slice(-4))}`);
  for (let turn = 0; turn < 40; turn += 1) await page.mouse.wheel(0, -600);
  await page.waitForTimeout(800);
};
const step = async (name, run) => { try { await run(); } catch (error) { console.log(`STOPPED ${name}: ${error.message.split("\n")[0]}`); await page.screenshot({ path: `${out}/${name}-stopped.png` }); } };
await driver.show("plan");
const picture = await driver.surface("plan").screenshot();
const blank = await page.evaluate(async (data) => { const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob()); const canvas = document.createElement("canvas"); canvas.width = image.width; canvas.height = image.height; const context = canvas.getContext("2d"); context.fillStyle = "#fff"; context.fillRect(0, 0, image.width, image.height); return canvas.toDataURL("image/png").split(",")[1]; }, picture.toString("base64"));
await driver.fitPlan(Buffer.from(blank, "base64"), 8, 6).catch((e) => console.log("fit", e.message));
console.log("calibration", JSON.stringify([driver.at(0, 0), driver.at(8, 6)].map((p) => p.map(Math.round))));
await step("nothing", async () => { await driver.idle(); await show("nothing"); await sections("nothing"); await scroll("nothing"); });
const wallAt = async () => { await driver.idle(); await driver.focus("plan"); await page.mouse.click(...driver.at(4, 0)); await page.waitForTimeout(1500); };
await step("wall", async () => { await wallAt(); await show("wall"); await scroll("wall"); });
await step("handle-click", async () => {
  await wallAt(); await driver.properties(); const axis = driver.node("bim-properties.axis.input"), before = await axis.inputValue();
  const [x, y] = driver.at(4, 0); await page.mouse.click(x, y - 3); await page.waitForTimeout(3000);
  console.log(`a single click 3 px beside the middle handle of the selected wall: axis ${before} then ${await axis.inputValue()}`);
  await page.screenshot({ path: `${out}/handle-click.png` });
  if ((await axis.inputValue()) !== before) { await driver.focus("plan"); await driver.undo(1); await wallAt(); }
});
await step("wall-edit", async () => {
  const name = driver.node("bim-properties.name.input"); await name.click(); await page.keyboard.press("ControlOrMeta+a"); await page.keyboard.type("Probe wall"); await page.keyboard.press("Tab"); await page.waitForTimeout(3000);
  console.log("name after edit", await name.inputValue());
});
await step("door", async () => { await driver.idle(); await driver.focus("plan"); await driver.arm("d"); const at = driver.at(2.5, 6); await page.mouse.move(...at, { steps: 5 }); await page.waitForTimeout(500); await page.mouse.click(...at); await page.waitForTimeout(2000); await driver.idle(); await page.mouse.click(...driver.at(2.5, 6)); await page.waitForTimeout(1500); await show("door"); await scroll("door"); });
await step("view", async () => {
  await driver.idle(); await driver.panel(driver.word("outliner"), language === "de" ? "Artefakt" : "Artifact"); await page.waitForTimeout(2000);
  const row = page.getByRole("treeitem").filter({ hasText: language === "de" ? /^(Plan|Grundriss|Ansichten|Views)/u : /^(Plan |Views)/u });
  console.log("outliner", JSON.stringify((await page.getByRole("treeitem").allInnerTexts()).map((t) => t.split("\n")[0]).slice(0, 60)));
  const views = page.getByRole("treeitem").filter({ hasText: /^(Views|Ansichten)/u }).first();
  if (await views.count()) { if ((await views.getAttribute("aria-expanded")) === "false") { await views.focus(); await page.keyboard.press("ArrowRight"); await page.waitForTimeout(1200); } }
  await row.filter({ hasText: /Ground|Erdgeschoss|EG/u }).first().click({ position: { x: 60, y: 8 } }); await page.waitForTimeout(2000);
  await show("view"); await sections("view"); await scroll("view");
});
await step("multi", async () => { await driver.idle(); await driver.focus("plan"); await page.keyboard.press("ControlOrMeta+a"); await page.waitForTimeout(3000); await show("multi"); await scroll("multi"); });
await browser.close();
