/** 🏃️ Quick sequences on the built note site, one case per browser turn: `node 🐍️host-quick.mjs <arrows|history|remove|checks|typing|insert|singles|then-type|then-delete|then-undo|close|fifty>`. */
import { chromium } from "playwright";
import { blockElement, blocks, byId, canvasSelector, focusCanvas, mod, plain, ready, scene, state, url } from "./🐍️journey-lib.mjs";

const which = process.argv[2] ?? "arrows";
const browser = await chromium.launch({ args: ["--use-angle=metal"] });
const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: "en-US" });
const page = await context.newPage();
const faults = [];
page.on("console", (message) => /refused|stale|fault|too-large/i.test(message.text()) && faults.push(message.text().slice(0, 220)));
page.on("pageerror", (error) => faults.push(String(error).slice(0, 200)));
const results = [];
const check = (label, pass, detail) => {
  results.push(Boolean(pass));
  console.log(`${pass ? "PASS" : "FAIL"} ${label}${detail === undefined ? "" : ` ${JSON.stringify(detail)?.slice(0, 300)}`}`);
};
await page.goto(url);
await ready(page);
const settle = (ms = 2500) => page.waitForTimeout(ms);
const find = async (id) => byId(await blocks(page), id);
const pick = async (id) => {
  await blockElement(page, id).click({ position: { x: 12, y: 12 } });
  await settle(1500);
};
const undo = () => page.keyboard.press(`${mod}+z`);
const redo = () => page.keyboard.press(`${mod}+Shift+z`);
const hold = async (key, times, gap) => {
  for (let i = 0; i < times; i++) {
    await page.keyboard.down(key);
    await page.waitForTimeout(gap);
  }
  await page.keyboard.up(key);
};

/** ⚖️ The canvas, the stored record without a reload and after one agree on where the sticky note is. */
const agree = async (label, moved) => {
  const drawn = await blockElement(page, "sample-sticky-a").evaluate((element) => parseFloat(element.style.left));
  const stored = (await find("sample-sticky-a")).x;
  check(`${label}: canvas and document agree on ${moved}`, Math.round(drawn) === moved && Math.round(stored) === moved, { drawn, stored });
  await page.reload();
  await ready(page);
  const after = (await find("sample-sticky-a")).x;
  check(`${label}: and after a reload`, Math.round(after) === moved, after);
};
const cases = {
  async arrows() {
    await pick("sample-sticky-a");
    const start = (await find("sample-sticky-a")).x;
    for (const times of [10, 140]) {
      const from = (await find("sample-sticky-a")).x;
      await hold("ArrowRight", times, 30);
      await settle();
      const now = (await find("sample-sticky-a")).x;
      check(`${times} held presses move exactly ${times}`, Math.round(now - from) === times, now - from);
      await undo();
      await settle();
      check(`one undo takes the whole hold of ${times} back`, Math.round((await find("sample-sticky-a")).x - from) === 0, (await find("sample-sticky-a")).x - from);
      await redo();
      await settle();
    }
    for (let i = 0; i < 10; i++) await page.keyboard.press("ArrowLeft", { delay: 5 }), await page.waitForTimeout(25);
    await settle(5000);
    check("10 separate quick presses all apply", Math.round((await find("sample-sticky-a")).x - start) === 140, (await find("sample-sticky-a")).x - start);
  },
  async history() {
    await pick("sample-sticky-a");
    const from = (await find("sample-sticky-a")).x;
    for (let i = 0; i < 8; i++) await page.keyboard.press("ArrowRight"), await page.waitForTimeout(40);
    await settle(5000);
    for (let i = 0; i < 8; i++) await undo(), await page.waitForTimeout(30);
    await settle(5000);
    check("8 quick undos all apply", Math.round((await find("sample-sticky-a")).x - from) === 0, (await find("sample-sticky-a")).x - from);
    for (let i = 0; i < 8; i++) await redo(), await page.waitForTimeout(30);
    await settle(5000);
    check("8 quick redos all apply", Math.round((await find("sample-sticky-a")).x - from) === 8, (await find("sample-sticky-a")).x - from);
  },
  async remove() {
    await pick("sample-sticky-a");
    const count = (await blocks(page)).length;
    for (let i = 0; i < 3; i++) await page.keyboard.press(`${mod}+d`), await page.waitForTimeout(40);
    await settle(5000);
    check("three quick duplicates give three blocks", (await blocks(page)).length === count + 3, (await blocks(page)).length - count);
    await focusCanvas(page);
    for (const id of ["sample-sticky-a", "sample-sticky-b", "sample-math"]) {
      await blockElement(page, id).click({ position: { x: 12, y: 12 } });
      await page.keyboard.press("Delete");
      await page.waitForTimeout(150);
    }
    await settle(5000);
    const left = (await blocks(page)).filter((block) => ["sample-sticky-a", "sample-sticky-b", "sample-math"].includes(block.id)).map((block) => block.id);
    check("three quick delete each take their block", left.length === 0, left);
  },
  async checks() {
    const boxes = page.locator(`${canvasSelector} [data-ink-world] input[aria-label^="Toggle done"]`);
    const before = await boxes.evaluateAll((all) => all.map((box) => box.checked));
    for (let i = 0; i < before.length; i++) await boxes.nth(i).click(), await page.waitForTimeout(60);
    await settle(6000);
    const after = await boxes.evaluateAll((all) => all.map((box) => box.checked));
    check("quick ticks all stick", after.every((value, i) => value !== before[i]), { before, after });
  },
  async typing() {
    for (const id of ["sample-title", "sample-intro"]) {
      const box = await blockElement(page, id).boundingBox();
      await page.mouse.dblclick(box.x + box.width - 6, box.y + box.height / 2);
      await page.waitForTimeout(700);
      await page.keyboard.press(`${mod}+ArrowDown`);
      await page.keyboard.type(` typed-${id.slice(7)}`);
    }
    await page.keyboard.press(`${mod}+Enter`);
    await settle(6000);
    const all = await blocks(page);
    check("both blocks keep what was typed", plain(byId(all, "sample-title")).includes("typed-title") && plain(byId(all, "sample-intro")).includes("typed-intro"), [plain(byId(all, "sample-title")), plain(byId(all, "sample-intro"))]);
  },
  async insert() {
    const count = (await blocks(page)).length;
    for (let i = 0; i < 4; i++) {
      await page.locator("[data-ink-insert-button]").focus();
      await page.keyboard.press("Enter");
      await page.locator('[data-ink-insert="note.sticky"]').focus();
      await page.keyboard.press("Enter");
      await page.waitForTimeout(60);
    }
    await settle(8000);
    check("four quick inserts give four blocks", (await blocks(page)).length === count + 4, (await blocks(page)).length - count);
  },
  async singles() {
    await pick("sample-sticky-a");
    for (let i = 0; i < 40; i++) await page.keyboard.press("ArrowRight"), await page.waitForTimeout(30);
    await settle(6000);
    await agree("40 single presses", 40);
  },
  async "then-type"() {
    await pick("sample-sticky-a");
    await page.keyboard.down("ArrowRight");
    for (let i = 0; i < 20; i++) await page.keyboard.down("ArrowRight"), await page.waitForTimeout(30);
    await page.keyboard.up("ArrowRight");
    const box = await blockElement(page, "sample-title").boundingBox();
    await page.mouse.dblclick(box.x + box.width - 6, box.y + box.height / 2);
    await page.keyboard.type("x");
    await page.keyboard.press(`${mod}+Enter`);
    await settle(6000);
    await agree("a hold followed at once by typing", 21);
  },
  async "then-delete"() {
    await pick("sample-sticky-a");
    const count = (await blocks(page)).length;
    for (let i = 0; i < 20; i++) await page.keyboard.down("ArrowRight"), await page.waitForTimeout(30);
    await page.keyboard.press("Delete");
    await page.keyboard.up("ArrowRight");
    await settle(6000);
    check("the moved block is deleted", (await find("sample-sticky-a")) === undefined && (await blocks(page)).length === count - 1, (await blocks(page)).length);
    await undo();
    await settle();
    await agree("and comes back where the hold left it", 20);
  },
  async "then-undo"() {
    await pick("sample-sticky-a");
    for (let i = 0; i < 20; i++) await page.keyboard.down("ArrowRight"), await page.waitForTimeout(30);
    await page.keyboard.up("ArrowRight");
    await undo();
    await settle(6000);
    await agree("a hold undone at once", 0);
  },
  async close() {
    await pick("sample-sticky-a");
    for (let i = 0; i < 20; i++) await page.keyboard.down("ArrowRight"), await page.waitForTimeout(30);
    await page.close({ runBeforeUnload: true });
    const again = await context.newPage();
    await again.goto(url);
    await ready(again);
    const x = byId(await blocks(again), "sample-sticky-a").x;
    check("a hold ended by closing the tab is stored (whole) or gone (whole), never part", Math.round(x) === 20 || Math.round(x) === 0, x);
  },
  async fifty() {
    await pick("sample-sticky-a");
    const count = (await blocks(page)).length;
    const notices = new Set();
    const watch = setInterval(async () => {
      for (const text of await page.locator("[data-semio-transient-notice], [data-ink-notice]").allInnerTexts().catch(() => [])) notices.add(text.replace(/\s+/g, " ").trim());
    }, 500);
    const started = Date.now();
    for (let i = 0; i < 50; i++) await page.keyboard.press(`${mod}+d`), await page.waitForTimeout(30);
    let stored = 0;
    for (let quiet = 0; quiet < 8 && Date.now() - started < 150000; await page.waitForTimeout(1000)) {
      const now = (await blocks(page)).length - count;
      quiet = now === stored ? quiet + 1 : 0;
      stored = now;
    }
    clearInterval(watch);
    console.log("settled after ms", Date.now() - started);
    await focusCanvas(page);
    await page.keyboard.press("Shift+1");
    await settle(3000);
    const drawn = (await page.locator(`${canvasSelector} [data-ink-world] [data-ink-block-id]`).count()) - count;
    await page.reload();
    await ready(page);
    const reloaded = (await blocks(page)).length - count;
    const stale = faults.filter((line) => /stale/i.test(line));
    console.log("FIFTY", JSON.stringify({ canvas: drawn, document: stored, afterReload: reloaded, staleConsole: stale.length, notices: [...notices].slice(0, 6) }));
    check("50 on the canvas, in the document and after the reload", drawn === 50 && stored === 50 && reloaded === 50, { drawn, stored, reloaded });
  },
};
await cases[which]();
check("no refusal or fault", faults.length === 0, faults.slice(0, 3));
await browser.close();
console.log(`== ${which}: ${results.filter(Boolean).length} passed, ${results.filter((pass) => !pass).length} failed`);
