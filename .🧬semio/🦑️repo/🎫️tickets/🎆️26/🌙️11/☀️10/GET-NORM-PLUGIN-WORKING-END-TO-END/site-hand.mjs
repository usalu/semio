// ✋️ The hand checks of a release in one browser: refused values with undo, fractions in whole-number fields, summaries, the empty document and the start page: node site-hand.mjs <url> <shot folder>
import { mkdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const { chromium } = await import("playwright");
const [url, shots] = process.argv.slice(2);
mkdirSync(shots, { recursive: true });
const harness = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "site-round-recheck.js"), "utf8");
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu"] });
const run = async (name, work) => {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1400 }, locale: "en-US" }), page = await context.newPage();
  console.log(`## ${name}`);
  try {
    await Promise.race([work(page), new Promise((_, fail) => setTimeout(() => fail(Error("no result in 4 minutes")), 240000))]);
  } catch (error) {
    console.log(`  ERROR ${error.message.split("\n")[0]}`);
  }
  await page.screenshot({ path: join(shots, `${name.replace(/\W+/g, "-")}.png`) }).catch(() => {});
  await context.close().catch(() => {});
};
const inside = async page => {
  await page.goto(`${url}/#din4108`);
  await page.waitForTimeout(2000);
  await page.evaluate(harness);
};
const sequence = (norm, path, values) => run(`${norm} ${path} ${values.join(" ")}`, async page => {
  await inside(page);
  const id = await page.evaluate(async ([norm, path]) => { await window.round.open(norm); window.round.state.until = performance.now() + 150000; return (await window.round.reach(path))?.id; }, [norm, path]);
  if (!id) return console.log(`  ${path}: field not found`);
  const read = before => page.evaluate(([id, before]) => {
    const view = document.querySelector("iframe").contentDocument, row = view.getElementById(id), input = row?.querySelector(":scope > * input");
    const lines = [...new Set(view.body.innerText.split("\n").filter(line => /could not|not accept|whole|must|at most|at least|allowed|between|nothing was changed|draft/i.test(line)))];
    return { field: input?.value, invalid: input?.getAttribute("aria-invalid") ?? "", alive: !/no longer updating|not responding/.test(view.body.textContent), said: lines.filter(line => !before.includes(line)).slice(0, 3), lines };
  }, [id, before]);
  let last = await read([]);
  console.log(`  opened: field ${last.field}`);
  for (const [step, value] of values.entries()) {
    await page.evaluate(async ([path, value]) => {
      const view = document.querySelector("iframe").contentDocument, window_ = view.defaultView, mac = /Mac/.test(window_.navigator.platform);
      if (value === "undo") { view.body.dispatchEvent(new window_.KeyboardEvent("keydown", { key: "z", code: "KeyZ", metaKey: mac, ctrlKey: !mac, bubbles: true, cancelable: true })); await new Promise(done => setTimeout(done, 1500)); }
      else await window.round.enter(path, value);
      await window.round.quiet(20000, 4000);
    }, [path, value]);
    const now = await read(last.lines);
    console.log(`  ${value}: field ${now.field}, invalid ${now.invalid || "-"}, alive ${now.alive}; said ${JSON.stringify(now.said)}`);
    await page.screenshot({ path: join(shots, `${norm}-${path.replace(/\W+/g, "-")}-${step}.png`) });
    last = now;
  }
});
await sequence("en1997", "geotechnicalCategory", ["6", "undo", "4", "3"]);
await sequence("en1996", "walls[id=wall-north].thicknessM", ["-1", "undo", "-2", "0.3"]);
await sequence("en1991", "floors[id=office-l1].area", ["-1", "undo", "120"]);
await sequence("en1996", "storeys", ["2.5", "undo", "3"]);
await run("start page", async page => {
  await page.goto(`${url}/`);
  await page.waitForTimeout(8000);
  await page.getByText("Skip", { exact: true }).first().click({ timeout: 8000 });
  await page.waitForTimeout(6000);
  console.log("  " + (await page.evaluate(() => `${document.title} | images ${[...document.images].filter(image => image.complete && image.naturalWidth).length}/${document.images.length} | ${document.body.innerText.replace(/\n+/g, " · ").slice(0, 600)}`)));
});
await run("new document", async page => {
  await page.goto(`${url}/#din4108`);
  await page.locator("[role=treeitem]").first().waitFor({ timeout: 60000 });
  await page.waitForTimeout(6000);
  await page.getByText("File", { exact: true }).first().click({ timeout: 8000 });
  await page.waitForTimeout(1500);
  console.log("  " + (await page.locator("[role=menuitem], [role=option]").allInnerTexts()).join(" · ").replace(/\s+/g, " ").slice(0, 500));
});
await browser.close();
