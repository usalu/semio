/** 🖱️ Gestures of the canvas host against the built note site with the real guest: `node 🐍️host-real.mjs [step…]`. */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6081/";
const shots = join(import.meta.dirname, "🗑️generated", "host", "real");
mkdirSync(shots, { recursive: true });
const mod = process.platform === "darwin" ? "Meta" : "Control";
const surface = '[data-surface-id*="note-composite"]';
const results = [];
let step = "";
const check = (label, pass, detail) => {
  results.push(Boolean(pass));
  console.log(`${pass ? "PASS" : "FAIL"} [${step}] ${label}${detail === undefined ? "" : ` ${JSON.stringify(detail)?.slice(0, 400)}`}`);
};
const browser = await chromium.launch({ args: ["--use-angle=metal"] });
const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: "en-US", permissions: ["clipboard-read", "clipboard-write"] });
const page = await context.newPage();
const faults = [];
page.on("pageerror", (error) => faults.push(`pageerror ${String(error).slice(0, 300)}`));
page.on("console", (message) => /fault|panick|refused|unreachable|Uncaught|unmapped|not-ui-safe|invalid-args/i.test(message.text()) && message.type() !== "debug" && faults.push(message.text().slice(0, 300)));
await page.goto(url);
await page.waitForSelector("[data-ink-block-id]", { state: "attached", timeout: 90000 });
await page.waitForTimeout(3500);

const h = {
  scene: () =>
    page.evaluate((selector) => {
      const root = document.querySelector(selector);
      let fiber = root[Object.keys(root).find((key) => key.startsWith("__reactFiber$"))];
      while (fiber && !fiber.memoizedProps?.node?.inkCanvas) fiber = fiber.return;
      let top = fiber;
      while (top.return) top = top.return;
      if (top.stateNode.current !== top && fiber.alternate) fiber = fiber.alternate;
      const ink = fiber.memoizedProps.node.inkCanvas;
      return { doc: JSON.parse(ink.documentJson), selection: JSON.parse(ink.selectionJson || "[]") };
    }, surface),
  blocks: async () => (await h.scene()).doc.blocks,
  block: async (id) => (await h.blocks()).find((block) => block.id === id),
  camera: () => page.locator(`${surface} [data-ink-world]`).evaluate((world) => {
    const [, x, y, zoom] = world.style.transform.match(/translate\((-?[\d.]+)px, (-?[\d.]+)px\) scale\(([\d.]+)\)/);
    return { x: Number(x), y: Number(y), zoom: Number(zoom) };
  }),
  canvas: () => page.locator(surface).boundingBox(),
  async at(x, y) {
    const camera = await h.camera();
    const canvas = await h.canvas();
    return { x: canvas.x + camera.x + x * camera.zoom, y: canvas.y + camera.y + y * camera.zoom };
  },
  box: (id) => page.locator(`${surface} [data-ink-block-id="${id}"]`).first().boundingBox(),
  settle: (ms = 700) => page.waitForTimeout(ms),
  async drag(from, to, steps = 10) {
    await page.mouse.move(from.x, from.y);
    await page.mouse.down();
    await page.mouse.move(to.x, to.y, { steps });
    await page.mouse.up();
    await h.settle();
  },
  async added(before) {
    const known = new Set(before.map((block) => block.id));
    return (await h.blocks()).filter((block) => !known.has(block.id));
  },
  async click(id) {
    const box = await h.box(id);
    await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
    await h.settle(400);
  },
  async empty() {
    const canvas = await h.canvas();
    await page.mouse.click(canvas.x + canvas.width - 40, canvas.y + canvas.height - 120);
    await h.settle(300);
  },
  async undo() {
    await page.locator(surface).focus();
    await page.keyboard.press(`${mod}+z`);
    await h.settle(900);
  },
  shot: (name) => page.screenshot({ path: join(shots, `${name}.png`) }),
  banner: () => page.evaluate(() => (document.body.innerText.match(/[^\n]*(try again|failed|refused|not allowed|could not)[^\n]*/i) ?? [null])[0]),
};

const { default: steps } = await import("./🐍️host-real-steps.mjs");
const wanted = process.argv.slice(2);
for (const [name, run] of Object.entries(steps)) {
  if (wanted.length && !wanted.includes(name)) continue;
  step = name;
  const before = faults.length;
  try {
    await run({ page, h, check, mod, surface, context, url });
  } catch (error) {
    check("ran to the end", false, String(error.message).slice(0, 500));
    await h.shot(`crash-${name}`);
    await page.keyboard.press("Escape");
  }
  const banner = await h.banner();
  if (banner) check("no error banner", false, banner);
  if (faults.length > before) check("no faults", false, faults.slice(before, before + 3));
}
await browser.close();
console.log(`== ${results.filter(Boolean).length} passed, ${results.filter((pass) => !pass).length} failed`);
