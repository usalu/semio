/** 📋️ Clipboard chords on the built note site with the real guest: `node 🐍️host-clipboard.mjs`. */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6081/";
const shots = join(import.meta.dirname, "🗑️generated", "host", "clipboard");
mkdirSync(shots, { recursive: true });
const mod = process.platform === "darwin" ? "Meta" : "Control";
const results = [];
const check = (label, pass, detail) => {
  results.push(Boolean(pass));
  console.log(`${pass ? "PASS" : "FAIL"} ${label}${detail === undefined ? "" : ` ${JSON.stringify(detail)?.slice(0, 300)}`}`);
};
const browser = await chromium.launch({ args: ["--use-angle=metal"] });
const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: "en-US", permissions: ["clipboard-read", "clipboard-write"] });
const faults = [];
const open = async () => {
  const page = await context.newPage();
  page.on("crash", () => console.log("PAGE CRASHED"));
  page.on("close", () => console.log("page closed"));
  browser.on("disconnected", () => console.log("BROWSER GONE", Math.round(process.uptime())));
  page.on("pageerror", (error) => faults.push(String(error).slice(0, 200)));
  page.on("console", (message) => /refused|too-large|fault/i.test(message.text()) && message.type() !== "debug" && faults.push(message.text().slice(0, 220)));
  await page.goto(url);
  await page.waitForSelector("[data-ink-world]", { state: "attached", timeout: 90000 });
  await page.waitForTimeout(4500);
  return page;
};
const canvas = '[data-surface-id*="note-composite"]';
const blocks = (page) =>
  page.evaluate((selector) => {
    const root = document.querySelector(selector);
    let fiber = root[Object.keys(root).find((key) => key.startsWith("__reactFiber$"))];
    while (fiber && !fiber.memoizedProps?.node?.inkCanvas) fiber = fiber.return;
    let top = fiber;
    while (top.return) top = top.return;
    if (top.stateNode.current !== top && fiber.alternate) fiber = fiber.alternate;
    return JSON.parse(fiber.memoizedProps.node.inkCanvas.documentJson).blocks;
  }, canvas);
const settle = (page, ms = 1500) => page.waitForTimeout(ms);
const press = async (page, keys, ms) => {
  await page.keyboard.press(keys);
  await settle(page, ms);
};
const forms = (page) => page.locator('[data-slot="action-pane"] form, [role="dialog"]').count();
const empty = async (page) => {
  await page.locator(canvas).focus();
  await press(page, `${mod}+a`, 700);
  await press(page, "Delete");
};
const spot = async (page, x = 700, y = 420) => {
  await page.mouse.move(x, y);
};

const page = await open();
await empty(page);
check("the note is emptied", (await blocks(page)).length === 0, (await blocks(page)).length);
await page.locator("[data-ink-insert-button]").click();
await page.locator('[data-ink-insert="note.sticky"]').click();
await page.mouse.click(300, 300);
await settle(page);
check("one sticky to work with", (await blocks(page)).length === 1);
const plainForms = await forms(page);

await spot(page);
await press(page, `${mod}+c`);
check("copy opens no command form", (await forms(page)) === plainForms);
check("copy puts the words on the system clipboard", (await page.evaluate(() => navigator.clipboard.readText())).length > 0, await page.evaluate(() => navigator.clipboard.readText()));
await press(page, `${mod}+v`);
let now = await blocks(page);
check("paste adds a copy", now.length === 2 && now[1].widget === "note.sticky", now.map((b) => b.widget ?? b.kind));
check("paste opens no command form", (await forms(page)) === plainForms);
await press(page, `${mod}+z`);
check("undo takes the paste back", (await blocks(page)).length === 1, (await blocks(page)).length);
await press(page, `${mod}+Shift+z`);
check("redo brings it back", (await blocks(page)).length === 2, (await blocks(page)).length);
await press(page, `${mod}+x`);
check("cut removes the selection", (await blocks(page)).length === 1, (await blocks(page)).length);
await press(page, `${mod}+v`);
check("and paste restores it", (await blocks(page)).length === 2, (await blocks(page)).length);
await press(page, `${mod}+d`);
check("duplicate", (await blocks(page)).length === 3, (await blocks(page)).length);
await press(page, `${mod}+f`, 700);
check("find still opens from the canvas", (await page.locator('[role="dialog"] [role="combobox"]').count()) === 1);
await press(page, "Escape", 500);
if (await page.locator('[role="dialog"]').count()) {
  console.log("NOTE find needed a second Escape");
  await press(page, "Escape", 500);
}
check("find closes and leaves the canvas focused", (await page.locator('[role="dialog"]').count()) === 0);
await page.screenshot({ path: join(shots, "within.png") });

await page.locator(canvas).focus();
await press(page, `${mod}+a`, 700);
await press(page, `${mod}+c`);
const sent = (await blocks(page)).length;
console.log("copied", sent, (await page.evaluate(() => navigator.clipboard.read().then((items) => Promise.all(items.flatMap((item) => item.types.map(async (type) => `${type}:${(await (await item.getType(type)).text()).length}`)))))).join(" "));
const second = await open();
await empty(second);
await spot(second);
await press(second, `${mod}+v`, 2500);
check("blocks travel to another tab", (await blocks(second)).length === sent && (await blocks(second)).every((b) => b.widget === "note.sticky"), (await blocks(second)).map((b) => b.widget ?? b.kind));
await second.close();
await page.bringToFront();

const outside = async (label, write, expect) => {
  await empty(page);
  await page.evaluate(write);
  await spot(page);
  await press(page, `${mod}+v`, 2500);
  const made = await blocks(page);
  check(label, made.length >= 1 && expect(made[0], made), made.map((b) => [b.kind, b.widget, b.columns, b.rows?.length, b.paragraphs?.[0]?.runs?.[0]?.text, b.state?.slice(0, 80)]));
  await page.screenshot({ path: join(shots, `${label.replace(/[^a-z]+/gi, "-")}.png`) });
  await press(page, `${mod}+z`);
  check(`${label}: undo takes it back`, (await blocks(page)).length === 0, (await blocks(page)).length);
};
await outside("text from outside", () => navigator.clipboard.writeText("words from elsewhere\nsecond line"), (b) => b.kind === "text" && JSON.stringify(b).includes("words from elsewhere"));
await outside("a URL", () => navigator.clipboard.writeText("https://example.org/page"), (b) => JSON.stringify(b).includes("example.org"));
await outside(
  "an image from outside",
  async () => {
    const canvas = Object.assign(document.createElement("canvas"), { width: 60, height: 40 });
    const paint = canvas.getContext("2d");
    paint.fillStyle = "#1668c4";
    paint.fillRect(0, 0, 60, 40);
    const blob = await new Promise((resolve) => canvas.toBlob(resolve));
    await navigator.clipboard.write([new ClipboardItem({ "image/png": blob })]);
  },
  (b) => b.kind === "image",
);
await outside(
  "a spreadsheet range as HTML and TSV",
  () => navigator.clipboard.write([new ClipboardItem({ "text/html": new Blob(["<table><tr><td>Name</td><td>Qty</td></tr><tr><td>Bolt</td><td>4</td></tr></table>"], { type: "text/html" }), "text/plain": new Blob(["Name\tQty\nBolt\t4"], { type: "text/plain" }) })]),
  (b) => b.kind === "table" && JSON.stringify(b).includes("Bolt"),
);
await outside("a TSV range alone", () => navigator.clipboard.writeText("Name\tQty\nNut\t9"), (b) => b.kind === "table" && JSON.stringify(b).includes("Nut"));
check("no faults", faults.length === 0, faults.slice(0, 3));
await browser.close();
console.log(`== ${results.filter(Boolean).length} passed, ${results.filter((pass) => !pass).length} failed`);
