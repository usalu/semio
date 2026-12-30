/** 🖱️ Browser journeys of the ink canvas host against the stand-in harness: `node 🐍️host-journeys.mjs [name…]`. */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

const base = process.env.SEMIO_HARNESS_URL ?? "http://127.0.0.1:6087/";
export const mod = process.platform === "darwin" ? "Meta" : "Control";
const shots = join(import.meta.dirname, "🗑️generated", "host", "shots");
const results = [];
let journeyName = "";
const check = (label, pass, detail) => {
  results.push({ journey: journeyName, label, pass: Boolean(pass) });
  console.log(`${pass ? "PASS" : "FAIL"} [${journeyName}] ${label}${detail === undefined ? "" : ` ${JSON.stringify(detail).slice(0, 700)}`}`);
};


async function open(query = "", options = {}) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, permissions: ["clipboard-read", "clipboard-write"], ...options });
  const page = await context.newPage();
  page.faults = [];
  page.on("console", (message) => ["error", "warning"].includes(message.type()) && !/font|OTS parsing/.test(message.text()) && !message.location().url.includes("%F0%9F%96%BC%EF%B8%8Fassets/") && page.faults.push(message.text().slice(0, 400)));
  page.on("pageerror", (error) => page.faults.push(`pageerror ${String(error.stack ?? error).slice(0, process.env.SEMIO_JOURNEY_STACK ? 4000 : 600)}`));
  await page.goto(base + query, { waitUntil: "load" });
  await page.waitForSelector('[data-surface-id="main"] [data-ink-block-id]');
  await page.waitForTimeout(250);
  return page;
}

const main = '[data-surface-id="main"]';
const h = {
  doc: (page) => page.evaluate(() => window.standIn.scene.doc),
  selection: (page) => page.evaluate(() => window.standIn.scene.selection),
  block: async (page, id) => (await h.doc(page)).blocks.find((b) => b.id === id),
  log: (page) => page.evaluate(() => window.standIn.log),
  clearLog: (page) => page.evaluate(() => void (window.standIn.log.length = 0)),
  commits: async (page) => (await h.log(page)).filter((e) => e.action === "inkApplyEvents" && e.args.phase !== "stream" && e.args.phase !== "abort"),
  utility: (page, name) => page.locator("button", { hasText: new RegExp(`^${name}$`) }).click(),
  box: (page, id) => page.locator(`${main} [data-ink-block-id="${id}"]`).first().boundingBox(),
  canvas: (page) => page.locator(main).boundingBox(),
  centre: async (page, id) => {
    const b = await h.box(page, id);
    return { x: b.x + b.width / 2, y: b.y + b.height / 2 };
  },
  async drag(page, from, to, { steps = 8, modifiers = [], hold } = {}) {
    for (const key of modifiers) await page.keyboard.down(key);
    await page.mouse.move(from.x, from.y);
    await page.mouse.down();
    await page.mouse.move(to.x, to.y, { steps });
    if (hold) await hold();
    await page.mouse.up();
    for (const key of modifiers) await page.keyboard.up(key);
    await page.waitForTimeout(80);
  },
  async at(page, x, y) {
    const c = await h.canvas(page);
    return { x: c.x + x, y: c.y + y };
  },
  shot: (page, name) => page.screenshot({ path: join(shots, `${name}.png`) }),
  settle: (page, ms = 150) => page.waitForTimeout(ms),
};

const journeys = Object.create(null);
export const journey = (name, run) => (journeys[name] = run);

const { default: register } = await import("./🐍️host-journeys-cases.mjs");
register({ journey, check, h, mod });

const wanted = process.argv.slice(2);
const unknown = wanted.filter((name) => !Object.hasOwn(journeys, name));
if (unknown.length) throw new Error("Unknown host journeys: " + unknown.join(", "));
const cases = Object.entries(journeys).filter(([name]) => !wanted.length || wanted.includes(name));
if (!cases.length) throw new Error("No host journeys are registered");
mkdirSync(shots, { recursive: true });
const graphics = process.platform === "darwin" ? ["--use-angle=metal", "--ignore-gpu-blocklist"] : ["--ignore-gpu-blocklist"];
const browser = await chromium.launch({ headless: true, args: graphics });
try {
  for (const [name, run] of cases) {
    journeyName = name;
    const firstCheck = results.length;
    const pages = [];
    const openTracked = async (...args) => {
      const page = await open(...args);
      pages.push(page);
      return page;
    };
    try {
      await run(openTracked);
    } catch (error) {
      check("journey ran to the end", false, String(error.stack ?? error).slice(0, 900));
      if (pages[0]) await h.shot(pages[0], `crash-${name}`).catch(() => {});
    }
    for (const page of pages) {
      if (page.faults.length) { check("no console faults", false, page.faults.slice(0, 4)); if (process.env.SEMIO_JOURNEY_STACK) console.log(page.faults[0]); }
      await page.context().close();
    }
    if (results.length === firstCheck) check("journey produced checks", false);
  }
} finally {
  await browser.close();
}
process.exitCode = results.some((result) => !result.pass) ? 1 : 0;
console.log(`== ${results.filter((r) => r.pass).length} passed, ${results.filter((r) => !r.pass).length} failed`);
