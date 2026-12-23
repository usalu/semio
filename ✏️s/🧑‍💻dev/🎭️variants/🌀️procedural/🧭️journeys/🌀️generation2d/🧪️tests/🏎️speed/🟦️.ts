/** 🏎️ Measures hover, one parameter change, pan and zoom of generation2d on documents of 6, 32 and 200 widgets and writes a table: times from an unarmed page, counters from an armed one. A measurement, not a law: it fails only when a document cannot be built or the guest sends no counters.
 * @see ../../../../../../../../🧰️framework/🔨️modules/🎭️actor/🩺️diagnostics/🟦️.ts */
import { writeFileSync } from "node:fs";
import type { Page } from "playwright";
import { test } from "../../../../../../../../🧰️framework/🔨️modules/⚙️runtime/🧪️test/🟦️.ts";
import { journeyServiceOriginV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts";
import { browserLaunchOptionsV1, launchBrowserV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

const SIZES = (process.env.SEMIO_SPEED_SIZES ?? "6,32,200").split(",").map(Number);
const PLANS: Readonly<Record<number, Readonly<{ first: number; doublings: number; last: number }>>> = { 6: { first: 2, doublings: 0, last: 0 }, 32: { first: 0, doublings: 3, last: 0 }, 200: { first: 2, doublings: 5, last: 8 } };
const PREVIEW = '[data-surface-id="generation2d.play.preview"] canvas';
const GRAPH = '[data-surface-id="generation2d.play.main"]';
const QUIET_MS = 1500;
const COLUMNS = ["ui.render", "preview.build", "canvas.frame", "canvas.path", "scene.page.read"] as const;

type Paint = { first: number | null; last: number | null };
type Sample = { paint: Paint; counters: Record<string, number> };
type Interaction = Readonly<{ name: string; samples: number; run: (page: Page, index: number) => Promise<void> }>;

async function previewCenter(page: Page): Promise<[number, number]> {
  const box = (await page.locator(PREVIEW).first().boundingBox())!;
  return [box.x + box.width / 2, box.y + box.height / 2];
}

const INTERACTIONS: readonly Interaction[] = [
  {
    name: "hover (30 moves)", samples: 1,
    async run(page) {
      const [x, y] = await previewCenter(page);
      for (let step = 0; step < 30; step++) await page.mouse.move(x - 75 + step * 5, y);
    },
  },
  { name: "one parameter change", samples: 5, run: (page, index) => page.getByRole("slider").first().press(index % 2 === 0 ? "ArrowRight" : "ArrowLeft") },
  {
    name: "pan (10 moves)", samples: 3,
    async run(page, index) {
      const [x, y] = await previewCenter(page), way = index % 2 === 0 ? 1 : -1;
      await page.mouse.move(x, y);
      await page.mouse.down({ button: "middle" });
      for (let step = 1; step <= 10; step++) await page.mouse.move(x + way * step * 8, y + way * step * 4);
      await page.mouse.up({ button: "middle" });
    },
  },
  {
    name: "zoom (1 wheel tick)", samples: 4,
    async run(page, index) {
      await page.mouse.move(...(await previewCenter(page)));
      await page.mouse.wheel(0, index % 2 === 0 ? -120 : 120);
    },
  },
];

function installProbe(armed: boolean): void {
  const host = window as unknown as { __semioCounters?: Record<string, number>; __semioSpeed: { start: number; first: number | null; last: number | null; any: number } };
  if (armed) {
    localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1");
    host.__semioCounters = {};
  } else localStorage.removeItem("SEMIO_RUNTIME_DIAGNOSTICS");
  host.__semioSpeed = { start: 0, first: null, last: null, any: 0 };
  const clear = CanvasRenderingContext2D.prototype.clearRect;
  CanvasRenderingContext2D.prototype.clearRect = function (...args) {
    const now = performance.now();
    host.__semioSpeed.any = now;
    if (this.canvas.closest?.('[data-surface-id="generation2d.play.preview"]')) {
      host.__semioSpeed.first ??= now;
      host.__semioSpeed.last = now;
    }
    clear.apply(this, args);
  };
}

async function quiet(page: Page, guest: Record<string, number>, limitMs: number): Promise<void> {
  const deadline = Date.now() + limitMs;
  let seen = "", since = Date.now();
  while (Date.now() < deadline) {
    await page.waitForTimeout(100);
    const now = JSON.stringify([await page.evaluate(() => [(window as unknown as { __semioSpeed: { any: number } }).__semioSpeed.any, (window as unknown as { __semioCounters?: unknown }).__semioCounters ?? null]), guest]);
    if (now !== seen) [seen, since] = [now, Date.now()];
    else if (Date.now() - since >= QUIET_MS) return;
  }
}

async function counters(page: Page, guest: Record<string, number>): Promise<Record<string, number>> {
  return { ...guest, ...(await page.evaluate(() => (window as unknown as { __semioCounters?: Record<string, number> }).__semioCounters ?? {})) };
}

async function widgets(page: Page): Promise<number> {
  return page.evaluate(selector => JSON.parse(document.querySelector(`${selector}[data-host-snapshot-json]`)?.getAttribute("data-host-snapshot-json") ?? '{"widgets":[]}').widgets.length, GRAPH);
}

async function reach(page: Page, count: number): Promise<void> {
  const deadline = Date.now() + 120_000;
  while ((await widgets(page)) !== count) {
    if (Date.now() > deadline) throw Error(`Expected ${count} widgets, found ${await widgets(page)}`);
    await page.waitForTimeout(250);
  }
}

async function addRectangles(page: Page, count: number): Promise<void> {
  if (count === 0) return;
  const shapes = page.locator('[data-ui-node-key="procedural2d-play-catalogue.draw/Shapes"]');
  if (!(await shapes.isVisible())) await page.locator('[id="framework.panel.catalogue"]').click();
  const rectangle = page.locator('[data-ui-node-key="procedural2d-play-catalogue.neuron.draw.shape.rect"]');
  if (!(await rectangle.isVisible())) await shapes.press("ArrowRight");
  for (let added = 0; added < count; added++) {
    const before = await widgets(page);
    await rectangle.getByRole("button").first().click();
    await reach(page, before + 1);
  }
}

async function build(page: Page, size: number, guest: Record<string, number>): Promise<void> {
  const plan = PLANS[size]!;
  await page.goto(new URL("/", journeyServiceOriginV1()).href, { waitUntil: "domcontentloaded" });
  await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 240_000 });
  await page.waitForTimeout(QUIET_MS);
  const introduction = page.locator('[id="ui.introduction.skip"]');
  if (await introduction.isVisible()) await introduction.click();
  await page.locator('[id="playground.navbar.fixture"]').click();
  await page.getByRole("option", { name: /demo/iu }).first().click();
  await reach(page, 4);
  await addRectangles(page, plan.first);
  for (let doubling = 0; doubling < plan.doublings; doubling++) {
    const before = await widgets(page), node = page.locator(`${GRAPH} li[data-graph-outline-node] button`).first();
    await node.press("ControlOrMeta+a");
    await node.press("ControlOrMeta+d");
    await reach(page, before * 2);
  }
  await addRectangles(page, plan.last);
  await reach(page, size);
  await quiet(page, guest, 120_000);
}

async function measure(size: number, armed: boolean): Promise<Map<string, Sample[]>> {
  const browser = await launchBrowserV1(browserLaunchOptionsV1());
  try {
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1000 } }), page = await context.newPage(), guest: Record<string, number> = {};
    page.on("console", message => {
      const body = /count ui\.render (\S+)/u.exec(message.text())?.[1];
      if (body === undefined) return;
      guest["ui.render"] = (guest["ui.render"] ?? 0) + 1;
      if (body.endsWith("preview")) guest["preview.build"] = (guest["preview.build"] ?? 0) + 1;
    });
    await context.addInitScript(installProbe, armed);
    await build(page, size, guest);
    if (armed && !guest["ui.render"]) throw Error("No guest counter line arrived: the served guests predate the counters or their console is not forwarded");
    const results = new Map<string, Sample[]>();
    for (const interaction of INTERACTIONS) {
      const samples: Sample[] = [];
      for (let index = 0; index < interaction.samples; index++) {
        const before = await counters(page, guest);
        const start = await page.evaluate(() => {
          const speed = (window as unknown as { __semioSpeed: { first: number | null; last: number | null } }).__semioSpeed;
          speed.first = speed.last = null;
          return performance.now();
        });
        await interaction.run(page, index);
        await quiet(page, guest, 60_000);
        const paint = await page.evaluate(from => {
          const speed = (window as unknown as { __semioSpeed: Paint }).__semioSpeed;
          return { first: speed.first === null ? null : speed.first - from, last: speed.last === null ? null : speed.last - from };
        }, start);
        const after = await counters(page, guest);
        samples.push({ paint, counters: Object.fromEntries(COLUMNS.map(name => [name, (after[name] ?? 0) - (before[name] ?? 0)])) });
      }
      results.set(interaction.name, samples);
    }
    return results;
  } finally {
    await browser.close();
  }
}

function median(values: readonly (number | null)[]): string {
  const sorted = values.filter((value): value is number => value !== null).sort((a, b) => a - b);
  return sorted.length === 0 ? "-" : sorted[Math.floor(sorted.length / 2)]!.toFixed(0);
}

const rows = [`| widgets | interaction | first paint ms | last paint ms | ${COLUMNS.join(" | ")} |`, `|${"---|".repeat(4 + COLUMNS.length)}`];

for (const size of SIZES)
  test(`generation2d speed ${size} widgets`, async () => {
    if (!PLANS[size]) throw Error(`No build plan for ${size} widgets`);
    const timed = await measure(size, false), counted = await measure(size, true);
    for (const interaction of INTERACTIONS) {
      const times = timed.get(interaction.name)!, counts = counted.get(interaction.name)!;
      rows.push(`| ${size} | ${interaction.name} | ${median(times.map(sample => sample.paint.first))} | ${median(times.map(sample => sample.paint.last))} | ${COLUMNS.map(name => median(counts.map(sample => sample.counters[name]!))).join(" | ")} |`);
    }
    const table = rows.join("\n") + "\n";
    process.stdout.write(table);
    if (process.env.SEMIO_SPEED_TABLE) writeFileSync(process.env.SEMIO_SPEED_TABLE, table);
  }, 1_800_000);
