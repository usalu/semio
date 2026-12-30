/** 🖱️ Context menus of the 3D and 5D block editors on a served site with real pointer input: right click on one of several selected
 * markers, long press by touch, and Shift+F10 after hovering. Run: `bun 🧪️context-menu-browser.ts <url of the editor> <block3d|block5d> <A|B|C>`. */
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { chromium, type Page } from "playwright";

const [url, editor, part] = [process.argv[2]!, process.argv[3]!, process.argv[4]!];
const out = join(import.meta.dirname, "🗑️generated", "context-menu");
await mkdir(out, { recursive: true });
const browser = await chromium.launch({ channel: "chrome", args: ["--renderer-process-limit=1"] });
try {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, hasTouch: part === "B" || part === "D" });
  await context.addInitScript(() => {
    const seen: string[] = ((globalThis as unknown as { __sent: string[] }).__sent = []);
    const post = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (this: Worker, message: unknown, ...rest: unknown[]) {
      const text: string[] = [];
      const walk = (value: unknown, depth: number): void => {
        if (depth > 6 || value === null || value === undefined) return;
        if (typeof value === "string") text.push(value);
        else if (value instanceof Uint8Array) text.push(new TextDecoder().decode(value.subarray(0, 4000)));
        else if (value instanceof ArrayBuffer) walk(new Uint8Array(value), depth + 1);
        else if (typeof value === "object") for (const [key, entry] of Object.entries(value)) { text.push(key); walk(entry, depth + 1); }
      };
      walk(message, 0);
      const line = text.join(" ").replace(/[^\x20-\x7e]+/g, " ");
      if (/interactionSelect|clearSelection|deleteSelection|duplicateSelection|addVortex|addGrip|openVortexSuggestions|contextMenu|context-menu/i.test(line)) seen.push(line.slice(0, 400));
      return (post as (...args: unknown[]) => void).call(this, message, ...rest);
    } as typeof post;
  });
  const page: Page = await context.newPage();
  const errors: string[] = [];
  page.on("console", (message) => { if (message.type() === "error" || /undeclared/i.test(message.text())) errors.push(message.text().slice(0, 300)); });
  await page.goto(url);
  await page.waitForSelector("[data-semio-os-ready]", { timeout: 90_000, state: "attached" });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
  const surface = page.locator(`[data-surface-id="window:${editor}-world"]`);
  await surface.locator("canvas").first().waitFor({ timeout: 45_000 });
  await page.waitForTimeout(5000);
  const box = (await surface.boundingBox())!;
  const attr = async (name: string) => JSON.parse((await surface.getAttribute(name)) || "null");
  const hits = (await attr("data-vortex-hits")) as { fullId: string; sx: number; sy: number }[];
  const at = (index: number) => [box.x + hits[index]!.sx, box.y + hits[index]!.sy] as const;
  const counts = async () => `markers ${(await attr("data-vortices-json")).length}, instances ${(await attr("data-instances-json")).length}`;
  const selected = async () => `selected ${JSON.stringify((await attr("data-selection-json")).selectedIds)} guest ${JSON.stringify((await attr("data-guest-selection-json")).selectedIds)}`;
  const rows = () => page.getByRole("menuitem").evaluateAll((elements) => elements.filter((element) => element.closest('[role="menu"]')).map((element) => element.textContent));
  const sent = async (title: string) => console.log(title, JSON.stringify(await page.evaluate(() => (globalThis as unknown as { __sent: string[] }).__sent.splice(0))));
  console.log(await counts(), box.width, box.height);
  if (part === "A") {
    const ordered = async () => (await page.evaluate(() => (globalThis as unknown as { __sent: string[] }).__sent.splice(0))).map((line) => (line.match(/\[\{"granularity.*?\}\]|\[\]/u)?.[0] ?? "") + " " + (line.match(/(interactionSelect|clearSelection|deleteSelection)/u)?.[0] ?? ""));
    const free = await page.evaluate((points) => points.map(([x, y]) => document.elementFromPoint(x!, y!)?.closest("[data-surface-id]") !== null && getComputedStyle(document.elementFromPoint(x!, y!)!).touchAction === "none"), hits.map((_, index) => at(index)));
    const visible = hits.map((_, index) => index).filter((index) => free[index]);
    const [first, second] = [hits.length - 1, hits.length - 2];
    console.log("markers on the scene", JSON.stringify(visible), "using", first, second);
    const select = async () => {
      await page.mouse.click(box.x + 60, box.y + 500);
      await page.waitForTimeout(1200);
      await page.mouse.click(...at(first));
      await page.waitForTimeout(1500);
      await page.keyboard.down("Shift");
      await page.mouse.click(...at(second));
      await page.keyboard.up("Shift");
      await page.waitForTimeout(2000);
      await ordered();
    };
    for (const index of [first, second]) for (const [dx, dy] of [[0, 0], [0, -14]]) {
      await select();
      const before = await selected();
      await page.mouse.click(at(index)[0] + dx!, at(index)[1] + dy!, { button: "right" });
      await page.waitForTimeout(2500);
      const menu = await rows();
      console.log(`marker ${index} +${dx},${dy}: ${before} => ${await selected()} | ${menu[4] ?? menu[0]} | ${JSON.stringify(await ordered())}`);
      await page.keyboard.press("Escape");
      await page.waitForTimeout(600);
    }
  } else if (part === "D") {
    const cdp = await context.newCDPSession(page);
    for (const [place, x, y] of [["a grip on the board", 360, 227], ["empty board space", 100, 780], ["empty board space again", 640, 780]] as const) {
      const before = await counts();
      await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] });
      await page.waitForTimeout(1500);
      const held = await rows();
      await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
      await page.waitForTimeout(2500);
      const after = await rows();
      console.log(`${held.length && after.length && before === (await counts()) ? "PASS" : "FAIL"} long press on ${place}: rows held ${held.length} (${held[0]}), after lifting ${after.length}, ${before} -> ${await counts()}`);
      await page.mouse.click(700, 400);
      await page.waitForTimeout(1000);
    }
  } else if (part === "B") {
    const cdp = await context.newCDPSession(page);
    const free = await page.evaluate((points) => points.map(([x, y]) => getComputedStyle(document.elementFromPoint(x!, y!)!).touchAction === "none"), hits.map((_, index) => at(index)));
    const marker = at(free.lastIndexOf(true));
    const what = (x: number, y: number) => page.evaluate(([x, y]) => { const element = document.elementFromPoint(x!, y!)!; return `${element.tagName} ${getComputedStyle(element).touchAction} ${element.closest("[data-surface-id]")?.getAttribute("data-surface-id") ?? "-"}`; }, [x, y]);
    for (const [place, x, y] of [["empty space low in the middle", box.x + box.width * 0.5, box.y + box.height * 0.82], ["empty space at the left", box.x + 60, box.y + box.height * 0.55], ["marker", marker[0], marker[1]], ["marker again", marker[0], marker[1]]] as const) {
      const before = await counts();
      console.log(place, Math.round(x), Math.round(y), await what(x, y));
      await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] });
      await page.waitForTimeout(1500);
      const held = await rows();
      await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
      await page.waitForTimeout(2500);
      const after = await rows();
      console.log(`${held.length && after.length && before === (await counts()) ? "PASS" : "FAIL"} ${place}: rows held ${held.length} (${held[0]}), after lifting ${after.length}, ${before} -> ${await counts()}`);
      if (place === "marker again") {
        const count = await counts();
        await page.getByRole("menuitem", { name: /Duplicate|Add Grip/u }).first().tap();
        await page.waitForTimeout(3000);
        console.log(`${count !== (await counts()) ? "PASS" : "FAIL"} a new tap on a row runs it: ${count} -> ${await counts()}`);
      }
      await page.keyboard.press("Escape");
      await page.keyboard.press("Escape");
      await page.waitForTimeout(1000);
    }
  } else {
    await page.mouse.move(...at(hits.length - 1), { steps: 4 });
    await page.waitForTimeout(800);
    await surface.focus();
    await page.keyboard.press("Shift+F10");
    await page.waitForTimeout(2500);
    console.log("menu:", JSON.stringify(await rows()));
    await sent("sent");
  }
  console.log("errors", JSON.stringify(errors.slice(0, 4)));
} finally {
  await browser.close();
}
