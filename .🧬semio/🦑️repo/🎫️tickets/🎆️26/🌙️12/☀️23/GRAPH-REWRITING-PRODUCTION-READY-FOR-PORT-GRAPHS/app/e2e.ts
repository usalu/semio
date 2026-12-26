/** 🧭️ Browser check of the Trinity rewriting editor static site: `bun e2e.ts [filter,…]` against a served folder (`E2E_URL`, default
 * port 6191). One headless Chromium, one scenario per fresh context; results and timings go to `../🗑️generated/e2e/results.json`.
 * @see ./e2e-report.md */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { loadPlaywrightV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";

const output = join(import.meta.dirname, "../🗑️generated/e2e");
const base = (process.env.E2E_URL ?? "http://127.0.0.1:6191").replace(/\/+$/, "");
const patience = Number(process.env.E2E_TIMEOUT_MS ?? 12_000);
mkdirSync(output, { recursive: true });
const { chromium } = await loadPlaywrightV1(join(import.meta.dirname, "../../../../../../../.."));
const launch = () => chromium.launch({ headless: true, channel: "chromium", args: process.env.E2E_WITHOUT_WEBGPU ? ["--disable-features=WebGPU,WebGPUService"] : ["--enable-unsafe-webgpu", "--enable-features=Vulkan,WebGPU", "--use-angle=metal", "--enable-gpu"] });
let browser = await launch();

type Any = any;
const hygiene = { consoleErrors: new Map<string, string>(), pageErrors: new Map<string, string>(), external: new Set<string>(), failedResponses: new Set<string>() };
const timings: Record<string, number> = {};
let page: Any, context: Any, scenario = "";

const LEFT = "Rule: find", RIGHT = "Rule: replace";
const CANVAS: Record<string, string> = { [LEFT]: "Rule left side", [RIGHT]: "Rule right side", Before: "Graph before rewriting", After: "Graph after rewriting" };
const sleep = (ms: number) => new Promise(wake => setTimeout(wake, ms));

function check(condition: unknown, message: string): asserts condition {
  if (!condition) throw new Error(message);
}

async function until<T>(read: () => Promise<T>, accept: (value: T) => boolean, message: string, within = patience): Promise<T> {
  const deadline = Date.now() + within;
  let last: T;
  do {
    last = await read().catch(error => error.message as T);
    if (accept(last)) return last;
    await sleep(100);
  } while (Date.now() < deadline);
  throw new Error(`${message} — saw: ${JSON.stringify(last).slice(0, 260)}`);
}

/** 🚪️ A fresh context on `path`, retried once when the shell does not come up. */
async function open(path = "", options: Any = {}): Promise<void> {
  for (let attempt = 1; ; attempt++) {
    await context?.close().catch(() => undefined);
    if (!browser.isConnected()) browser = await launch();
    context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-US", acceptDownloads: true, ...options });
    page = await context.newPage();
    page.setDefaultTimeout(patience);
    page.on("console", (message: Any) => message.type() === "error" && hygiene.consoleErrors.set(message.text().split("\n")[0].slice(0, 200), scenario));
    page.on("pageerror", (error: Error) => hygiene.pageErrors.set(error.message.slice(0, 200), scenario));
    page.on("request", (request: Any) => {
      const url = new URL(request.url());
      if (url.origin !== new URL(base).origin && !["data:", "blob:"].includes(url.protocol)) hygiene.external.add(request.url());
    });
    page.on("response", (response: Any) => response.status() >= 400 && hygiene.failedResponses.add(`${response.status()} ${decodeURIComponent(response.url())}`));
    try {
      await page.goto(`${base}/${path}`);
      await ready();
      return;
    } catch (error) {
      if (attempt > 1) throw error;
      console.log(`     boot retried for ${scenario}`);
    }
  }
}

async function ready(): Promise<void> {
  await page.waitForSelector("[role=application]", { timeout: 60_000 });
  await until(() => page.locator("[role=application] [role=application]").count(), (count: number) => count > 0, "no node graph mounted", 30_000);
  await sleep(1500);
}

const panel = (name: string) => page.getByRole("tabpanel", { name, exact: true });
const button = (window: string, name: string) => panel(window).getByRole("button", { name, exact: true });
const snapshot = async (window: string): Promise<string> => (await panel(window).ariaSnapshot()).replace(/[0-9a-f]{8}-[0-9a-f-]{27}/g, "id");
const nodes = async (window: string): Promise<string[]> => [...(await snapshot(window)).matchAll(/button "([^"]*, node, [^"]*)"/g)].map(found => found[1]);
const connections = async (window: string): Promise<string[]> => [...(await snapshot(window)).matchAll(/listitem: "?([^\n]*→[^\n"]*)/g)].map(found => found[1]);
const counts = async (window: string): Promise<string> => /(\d+) Nodes, (\d+) Connections/.exec(await snapshot(window))?.slice(1).join("/") ?? "?";
const words = async (window: string): Promise<string> => (await panel(window).getByRole("paragraph").allInnerTexts()).join(" | ");
const alerts = async (): Promise<string> => (await page.getByRole("alert").allInnerTexts()).join(" | ");
const jack = async (): Promise<string> => panel("Rule text").getByRole("textbox").inputValue();
const field = (name: string) => panel("Parameters").getByRole(/limit/.test(name) ? "spinbutton" : "textbox", { name, exact: true });
const picker = () => page.getByRole("combobox", { name: "Example" });
const expectCounts = (window: string, expected: string) => until(() => counts(window), value => value === expected, `${window} nodes/connections are not ${expected}`);
const expectWords = (window: string, pattern: RegExp, within = patience) => until(() => words(window), value => pattern.test(value), `${window} never read ${pattern}`, within);
const expectNode = (window: string, pattern: RegExp) => until(() => nodes(window), list => list.some(node => pattern.test(node)), `${window} has no node ${pattern}`);
const current = (window = "After", pattern = /Finished|Stopped|Cycle|cannot run/) => until(() => words(window), value => pattern.test(value) && !/Outdated|Rewriting…/.test(value), `${window} stayed stale`);

async function commit(name: string, value: string): Promise<void> {
  await field(name).fill(value);
  await field(name).press("Enter");
}

async function choose(example: string): Promise<void> {
  await picker().click();
  await page.getByRole("option", { name: example, exact: true }).click();
  await sleep(1500);
}

async function menu(top: string, item: string | RegExp): Promise<void> {
  await page.getByRole("menuitem", { name: top, exact: true }).click();
  await page.locator("[role=menu] [role^=menuitem]").filter({ hasText: item }).first().click();
  await sleep(700);
}

async function execute(values: Record<string, string> = {}): Promise<void> {
  for (const [name, value] of Object.entries(values)) {
    const text = page.getByRole("textbox", { name, exact: true }).last();
    if (await text.count()) await text.fill(value);
    else {
      await page.getByRole("combobox", { name, exact: true }).last().click();
      await page.getByRole("option", { name: value, exact: true }).click();
    }
  }
  await page.getByRole("button", { name: "Execute", exact: true }).last().click();
}

/** 🖱️ Selects in a canvas with its keyboard: `count` nodes from the first one. */
async function pick(window: string, count = 1): Promise<void> {
  await panel(window).getByRole("application", { name: CANVAS[window] }).getByRole("application").focus();
  await page.keyboard.press("Escape");
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("Enter");
  for (let index = 1; index < count; index++) {
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("Shift+Enter");
  }
  await sleep(700);
}

async function selectAll(window: string): Promise<void> {
  await panel(window).getByRole("application", { name: CANVAS[window] }).getByRole("application").focus();
  await page.keyboard.press("ControlOrMeta+a");
  await sleep(700);
}

async function press(window: string, name: string): Promise<void> {
  await until(() => button(window, name).isEnabled(), enabled => enabled === true, `${window} button ${name} stays disabled`);
  await button(window, name).click();
}

const undo = () => page.keyboard.press("ControlOrMeta+z");
const redo = () => page.keyboard.press("ControlOrMeta+Shift+z");
const image = async (window: string): Promise<string> => (await panel(window).getByRole("application", { name: CANVAS[window] }).screenshot()).toString("base64");

/** ✂️ Dark pixels on the rim of a canvas image: a frame or a wire that leaves the picture. */
const inkAtEdge = (data: string): Promise<number> => page.evaluate(async (source: string) => {
  const bitmap = await createImageBitmap(await (await fetch(`data:image/png;base64,${source}`)).blob());
  const canvas = new OffscreenCanvas(bitmap.width, bitmap.height).getContext("2d")!;
  canvas.drawImage(bitmap, 0, 0);
  const { data: pixels } = canvas.getImageData(4, 4, bitmap.width - 8, bitmap.height - 8), width = bitmap.width - 8, height = bitmap.height - 8;
  let ink = 0;
  for (let at = 0; at < width * height; at++) {
    const x = at % width, y = Math.floor(at / width);
    if ((x < 2 || y < 2 || x >= width - 2 || y >= height - 2) && pixels[at * 4]! + pixels[at * 4 + 1]! + pixels[at * 4 + 2]! < 180) ink++;
  }
  return ink;
}, data);

/** 🖼️ The share of pixels two canvas images differ in. */
const difference = (first: string, second: string): Promise<number> => page.evaluate(async ([one, two]: string[]) => {
  const pixels = async (data: string) => {
    const bitmap = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
    const canvas = new OffscreenCanvas(bitmap.width, bitmap.height).getContext("2d")!;
    canvas.drawImage(bitmap, 0, 0);
    return canvas.getImageData(0, 0, bitmap.width, bitmap.height).data;
  };
  const [left, right] = [await pixels(one), await pixels(two)];
  let differing = 0;
  for (let index = 0; index < left.length; index += 4) if (Math.abs(left[index] - right[index]) + Math.abs(left[index + 1] - right[index + 1]) + Math.abs(left[index + 2] - right[index + 2]) > 60) differing++;
  return differing / (left.length / 4);
}, [first, second]);

/** ⏱️ Milliseconds from Enter in a parameter field to the last change of the After window. */
async function settle(name: string, value: string): Promise<number> {
  await field(name).fill(value);
  await panel("After").evaluate((root: Element) => {
    const probe = { start: 0, last: 0 };
    window.addEventListener("keydown", () => (probe.start = performance.now()), { capture: true, once: true });
    new MutationObserver(() => probe.start && (probe.last = performance.now() - probe.start)).observe(root, { subtree: true, childList: true, characterData: true, attributes: true });
    (window as Any).__settle = probe;
  });
  await field(name).press("Enter");
  await sleep(4000);
  return Math.round(await page.evaluate(() => (window as Any).__settle.last));
}

/** 📍️ Where a point of a graph is on the screen. */
async function spot(window: string, [x, y]: [number, number]): Promise<[number, number]> {
  const canvas = panel(window).locator("[data-viewport-camera-json]").first();
  const [camera, box] = [JSON.parse((await canvas.getAttribute("data-viewport-camera-json"))!), (await canvas.boundingBox())!];
  return [box.x + box.width / 2 + (x - camera.x) * camera.zoom, box.y + box.height / 2 + (y - camera.y) * camera.zoom];
}

async function drag(from: [number, number], to: [number, number]): Promise<void> {
  await page.mouse.move(...from);
  await page.mouse.down();
  await page.mouse.move(...to, { steps: 12 });
  await page.mouse.up();
  await sleep(1500);
}

async function role(name: string, mark: RegExp): Promise<void> {
  await open();
  await pick(LEFT);
  await press(LEFT, name);
  await expectNode(LEFT, mark);
  await undo();
  await until(() => nodes(LEFT), list => list.every(node => /kept:/.test(node)), "undo did not restore the roles");
}

/** 🧩️ The middle of the demo node without an edge. */
const ORPHAN: [number, number] = [480, 50];

const EXAMPLES = [
  { name: "Demo", id: "demo", before: "9/6", after: /Finished after 1 step/ },
  { name: "Prune stubs", id: "prune-stubs", before: "4/3", after: /Finished after 3 steps/ },
  { name: "Cap open ports", id: "cap-open-ports", before: "4/1", after: /Finished after 2 steps/ },
  { name: "Grow a chain", id: "grow-chain", before: "1/0", after: /Stopped at the step limit of 8/ },
];

async function viaPalette(example: string, outcome: RegExp): Promise<void> {
  await open();
  await menu("Actions", "Example…");
  await page.getByRole("combobox", { name: "Example", exact: true }).last().click();
  await page.getByRole("option", { name: example, exact: true }).click();
  await execute();
  await expectWords("After", outcome);
}

async function inPicker(example: string, outcome: RegExp): Promise<void> {
  await open();
  await picker().click();
  const offered = await page.getByRole("option").allInnerTexts();
  check(offered.includes(example), `picker offers only ${offered.join(", ")}`);
  await page.getByRole("option", { name: example, exact: true }).click();
  await expectWords("After", outcome);
}

/** 🕰️ Opens the history edit form of the last change that reads `change`, below the command row that reads `command`. */
async function editPast(command: RegExp, change: RegExp, verb = "Edit"): Promise<void> {
  if (!(await page.getByRole("treeitem").filter({ hasText: "Commit Checkpoint" }).count())) await page.getByRole("button", { name: /History/ }).last().click();
  await sleep(1000);
  const row = page.getByRole("treeitem").filter({ hasText: command }).last();
  if ((await row.getAttribute("aria-expanded")) === "false") {
    await row.click();
    await sleep(300);
    await page.keyboard.press("ArrowRight");
  }
  await sleep(1200);
  await page.getByRole("treeitem").filter({ hasText: change }).filter({ has: page.locator("button", { hasText: verb }) }).last().locator("button").filter({ hasText: new RegExp(`^${verb}$`) }).last().click();
  await until(() => page.getByText("Accept draft").count(), (count: number) => count > 0, "history editing did not open");
  await sleep(800);
}

async function reloaded(): Promise<void> {
  await sleep(2500);
  await page.reload();
  await ready();
}

async function switchLine(line: string): Promise<void> {
  if (!(await page.getByRole("treeitem").filter({ hasText: "Commit Checkpoint" }).count())) await page.getByRole("button", { name: /History/ }).last().click();
  await sleep(900);
  await page.getByRole("treeitem").filter({ hasText: new RegExp(`^${line}`) }).filter({ has: page.locator("button", { hasText: "Switch" }) }).last().locator("button").filter({ hasText: /^Switch$/ }).last().click();
}

async function acceptPast(): Promise<void> {
  await sleep(1200);
  await page.getByText("Accept draft").last().click();
  await until(() => page.getByText("Finalize…").count(), (count: number) => count > 0, "the edited history was not offered for finalizing");
  await page.getByText("Finalize…").last().click();
  await page.getByText(/^Overwrite/).last().click();
  await until(() => page.getByText("Exit history editing").count(), (count: number) => count === 0, "history editing did not end");
  check(!/restarted|Invalid|refused/i.test(await alerts()), `history edit reported: ${await alerts()}`);
}

/** 🚩️ Runs one action of the history panel, which must be offered. */
async function historyAction(name: string): Promise<void> {
  if (!(await page.getByRole("treeitem").filter({ hasText: "Commit Checkpoint" }).count())) await page.getByRole("button", { name: /History/ }).last().click();
  await sleep(900);
  const row = page.getByRole("treeitem").filter({ hasText: new RegExp(`^${name}`) }).first();
  await until(() => row.getAttribute("aria-disabled"), (disabled: string | null) => disabled !== "true", `${name} is not offered`);
  await row.click();
  await sleep(2000);
}

const scenarios: Record<string, () => Promise<void | string>> = {
  "13 checkpoint takes back a graph that was untouched": async () => {
    await open("?example=cap-open-ports");
    await commit("Step limit", "77");
    await historyAction("Commit Checkpoint");
    await button("After", "Apply to graph").click();
    await expectCounts("Before", "6/3");
    await historyAction("Checkout Checkpoint");
    await expectCounts("Before", "4/1");
  },
  "13 checkpoint of a graph change alone": async () => {
    await open("?example=cap-open-ports");
    await button("After", "Apply to graph").click();
    await expectCounts("Before", "6/3");
    await historyAction("Commit Checkpoint");
    await pick("Before");
    await page.keyboard.press("Delete");
    await expectCounts("Before", "5/2");
    await historyAction("Checkout Checkpoint");
    await expectCounts("Before", "6/3");
  },
  "13 first change in the graph is kept over a reload": async () => {
    await open("?example=cap-open-ports");
    await button("After", "Apply to graph").click();
    await expectCounts("Before", "6/3");
    await until(() => page.getByText("Saved in this browser.").count(), (count: number) => count > 0, "the document was never saved");
    await page.reload();
    await ready();
    await expectCounts("Before", "6/3");
  },
  "13 undo and redo after a reload": async () => {
    await open("?example=cap-open-ports");
    await commit("Step limit", "77");
    await button("After", "Apply to graph").click();
    await expectCounts("Before", "6/3");
    await until(() => page.getByText("Saved in this browser.").count(), (count: number) => count > 0, "the document was never saved");
    for (let visit = 1; visit <= 2; visit++) {
      await reloaded();
      await expectCounts("Before", "6/3");
      await menu("Edit", "Undo");
      await expectCounts("Before", "4/1");
      await menu("Edit", "Undo");
      await until(() => field("Step limit").inputValue(), value => value !== "77", `visit ${visit}: the parameter was not undone`);
      await menu("Edit", "Redo");
      await menu("Edit", "Redo");
      await expectCounts("Before", "6/3");
      await until(() => field("Step limit").inputValue(), value => value === "77", `visit ${visit}: the parameter was not redone`);
    }
  },
  "13 quick changes while the first save starts": async () => {
    const edits = { "Step limit": "11", "Size limit": "2222", "Match limit": "333", label: "quick" };
    for (const pause of [60, 150, 250, 400]) {
      await open();
      for (const [name, value] of Object.entries(edits)) {
        await commit(name, value);
        await sleep(pause);
      }
      const kept = async () => (await Promise.all(Object.keys(edits).map(name => field(name).inputValue()))).join();
      const wanted = Object.values(edits).join();
      await until(kept, value => value === wanted, `changes ${pause} ms apart were lost`);
      await until(() => page.getByText("Saved in this browser.").count(), (count: number) => count > 0, `changes ${pause} ms apart were never saved`);
      await reloaded();
      await until(kept, value => value === wanted, `changes ${pause} ms apart were lost over a reload`);
    }
  },
  "13 typing goes on while the first save starts": async () => {
    for (const delay of [60, 90, 140]) {
      await open();
      await commit("Step limit", "77");
      await field("Condition").click();
      await page.keyboard.press("ControlOrMeta+a");
      await page.keyboard.type("a.name = 1 and 2 = 2 or 3 = 3", { delay });
      await until(() => page.getByText("Saved in this browser.").count(), (count: number) => count > 0, "never saved");
      await sleep(600);
      const typed = await field("Condition").inputValue();
      check(typed === "a.name = 1 and 2 = 2 or 3 = 3", `typing was disturbed: ${typed}`);
    }
    await expression("");
    await page.keyboard.type("a.name = 1 and 2 = 2 or 3 = 3", { delay: 90 });
    await commit("Step limit", "77");
    await sleep(2500);
    const text = await panel("Expression").getByRole("textbox").inputValue();
    check(text === "a.name = 1 and 2 = 2 or 3 = 3", `the expression draft was disturbed: ${text}`);
  },
  "13 a large edit is loaded again": async () => {
    await open("?example=cap-open-ports");
    await menu("File", "Export Graph");
    const [download] = await Promise.all([page.waitForEvent("download"), execute()]);
    const graph = JSON.parse(readFileSync(await download.path(), "utf8"));
    const row = graph.graph.nodes.find((node: Any) => node.kind === "Piece");
    const spent: string[] = [];
    const holds = async (total: number): Promise<boolean> => total <= 400 ? (await counts("Before")).startsWith(`${total}/`) : new RegExp(`${total}|${total.toLocaleString("en-US")}`).test(await words("Before"));
    for (const count of [300, 500, 800]) {
      const nodes = Array.from({ length: count }, (_, index) => ({ ...row, id: { value: `m${index}` }, label: `m${index}`, position: { x: (index % 40) * 160, y: Math.floor(index / 40) * 120 } }));
      await open("?example=cap-open-ports");
      await importFile("large.json", Buffer.from(JSON.stringify({ ...graph, graph: { ...graph.graph, nodes, edges: [] } })));
      await until(() => holds(count), held => held, `${count} nodes were not imported`, 60_000);
      await current("After");
      await until(() => words("After"), value => /Finished/.test(value), `the preview of ${count} nodes never finished`, 90_000);
      for (let round = 1; !(await holds(count * 2)); round++) {
        check(round <= Math.ceil(count / 300), `${count} caps needed more than ${round - 1} rounds`);
        await until(() => button("After", "Apply to graph").isEnabled(), (enabled: boolean) => enabled, "nothing to apply", 90_000);
        await button("After", "Apply to graph").click();
        await until(() => holds(Math.min(count + round * 300, count * 2)), held => held, `round ${round} of ${count} caps was not applied`, 90_000);
        if (count > round * 300) check(/of \d+ steps were applied/.test(await alerts()), "applying a part was not announced");
        await until(() => words("After"), value => !/Outdated|Rewriting…/.test(value), "the preview after a round never settled", 90_000);
      }
      await until(() => page.getByText("Saved in this browser.").count(), (found: number) => found > 0, `${count} caps were never saved`, 60_000);
      await sleep(3000);
      const started = Date.now();
      await page.reload();
      await page.waitForSelector("[role=application]", { timeout: 60_000 });
      await until(() => holds(count * 2), held => held, `${count} caps were lost over a reload`, 90_000);
      spent.push(`${count}: ${Date.now() - started} ms`);
    }
    return spent.join(", ");
  },
  "13 the whole result stays in sight until the view is moved": async () => {
    await open("?example=cap-open-ports");
    await current();
    await until(async () => inkAtEdge(await image("After")), ink => ink === 0, "After cuts off a node");
    const canvas = await panel("After").getByRole("application", { name: CANVAS.After }).boundingBox();
    await page.mouse.move(canvas!.x + 40, canvas!.y + canvas!.height - 40);
    await page.mouse.wheel(0, -400);
    await until(async () => inkAtEdge(await image("After")), ink => ink > 0, "zooming in did not move nodes over the edge");
    const camera = () => panel("After").locator("[data-viewport-camera-json]").first().getAttribute("data-viewport-camera-json");
    const moved = await camera();
    await press("After", "Previous step");
    await sleep(1500);
    check(await camera() === moved, "a view the user moved was framed again");
  },

  "13 the last parameter line is clear of the window's tabs": async () => {
    await open("?example=cap-open-ports");
    const last = panel("Parameters").getByRole("textbox").last();
    await panel("Parameters").hover();
    await page.mouse.wheel(0, 5000);
    await sleep(700);
    const covered = await last.evaluate((field: Element) => {
      const box = field.getBoundingClientRect();
      return document.elementFromPoint(box.left + 8, box.top + box.height / 2) !== field;
    });
    check(!covered, "a tab covers the last parameter line");
  },

  "13 a new chain stands side by side": async () => {
    await open("?example=grow-chain");
    await current();
    await expectCounts("After", "9/8");
    const chained = (await connections("After")).map(edge => /^(\S+) · out → (\S+) · in/.exec(edge)!.slice(1));
    check(new Set(chained.map(([from]) => from)).size === 8, `the chain branches: ${chained.join(" | ")}`);
  },
  "13 dark mode darkens the graphs": async () => {
    await open("?example=cap-open-ports", { colorScheme: "dark" });
    await current();
    for (const window of [LEFT, RIGHT, "Before", "After"]) {
      const [light, text] = await page.evaluate(async (data: string) => {
        const bitmap = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
        const canvas = new OffscreenCanvas(bitmap.width, bitmap.height).getContext("2d")!;
        canvas.drawImage(bitmap, 0, 0);
        const { data: pixels } = canvas.getImageData(0, 0, bitmap.width, bitmap.height);
        let bright = 0, white = 0;
        for (let at = 0; at < pixels.length; at += 4) {
          const sum = pixels[at]! + pixels[at + 1]! + pixels[at + 2]!;
          if (sum > 450) bright++;
          if (sum > 660) white++;
        }
        return [bright / (pixels.length / 4), white];
      }, await image(window));
      check(text > 40, `${window} has no light text in dark mode: ${text} pixels`);
      check(light < 0.2, `${window} is ${Math.round(light * 100)} % bright in dark mode`);
    }
  },
  "13 a blank rule says how to begin": async () => {
    await open("?example=blank");
    await expectWords(LEFT, /The rule is empty/);
    await expectWords("Before", /The graph is empty/);
  },
  "13 pinching on a graph leaves the page alone": async () => {
    await open("?example=cap-open-ports");
    await current();
    await page.evaluate(() => {
      (window as Any).__pinches = [];
      window.addEventListener("wheel", event => setTimeout(() => (window as Any).__pinches.push(event.defaultPrevented), 0));
    });
    for (const window of [LEFT, RIGHT, "Before", "After", "Rule text"]) {
      const box = (await panel(window).boundingBox())!;
      await page.mouse.move(box.x + box.width / 2, box.y + box.height * 0.6);
      await page.keyboard.down("Control");
      await page.mouse.wheel(0, -60);
      await page.keyboard.up("Control");
      await sleep(200);
    }
    const kept = await page.evaluate(() => (window as Any).__pinches);
    check(kept.length === 5 && kept.every(Boolean), `the page would zoom: ${kept}`);
  },
  "13 the mouse places the cursor and selects in an expression": async () => {
    await open("?example=cap-open-ports");
    await page.getByRole("tab", { name: /Expression/ }).first().click();
    await sleep(1000);
    const text = panel("Expression").getByRole("textbox").first();
    const box = (await text.boundingBox())!;
    const line = box.y + 18, at = (x: number): [number, number] => [box.x + 68 + x, line];
    const holds = (wanted: RegExp) => until(() => text.inputValue(), (value: string) => wanted.test(value), `the expression is not ${wanted}`);
    await page.mouse.click(box.x + 300, box.y + 60);
    await page.keyboard.type("alpha beta gamma");
    await holds(/^alpha beta gamma$/);
    await page.mouse.click(...at(18));
    await page.keyboard.type("X");
    await holds(/^\w+Xp?h?a? beta gamma$/);
    await page.mouse.dblclick(...at(50));
    await page.keyboard.type("word");
    await holds(/^\S+ word gamma$/);
    await page.mouse.move(...at(1));
    await page.mouse.down();
    await page.mouse.move(box.x + 390, line, { steps: 8 });
    await page.mouse.up();
    await page.keyboard.type("all");
    await holds(/^all$/);
  },
  "13 nodes dragged from the catalogue land in the graph": async () => {
    await open("?example=cap-open-ports");
    await page.getByRole("button", { name: /Catalogue/ }).first().click();
    const row = page.getByRole("treeitem").filter({ hasText: /^Base$/ }).first();
    for (const [window, before, after, spotAt] of [[LEFT, "2/1", "3/1", [0.85, 0.85]], [RIGHT, "3/1", "4/1", [0.6, 0.85]], ["Before", "4/1", "5/1", [0.85, 0.4]]] as const) {
      await expectCounts(window, before);
      const [from, to] = [(await row.boundingBox())!, (await panel(window).boundingBox())!];
      await page.mouse.move(from.x + 80, from.y + from.height / 2);
      await page.mouse.down();
      await page.mouse.move(from.x + 160, from.y + 60, { steps: 4 });
      await page.mouse.move(to.x + to.width * spotAt[0], to.y + to.height * spotAt[1], { steps: 8 });
      await page.mouse.up();
      await expectCounts(window, after);
    }
  },
  "13 past parameter value": async () => {
    await open();
    await commit("label", "first");
    await sleep(1200);
    await editPast(/arameter binding/, /arameter binding/);
    const value = page.getByRole("textbox", { name: "New Value", exact: true }).last();
    await value.fill("past");
    await value.press("Enter");
    await acceptPast();
    await until(() => field("label").inputValue(), (text: string) => text === "past", "the parameter kept its old value");
    await reloaded();
    await until(() => field("label").inputValue(), (text: string) => text === "past", "the parameter lost its edited past over a reload");
  },
  "13 an alternative of an edited history keeps its own graph": async () => {
    await open();
    await commit("label", "first");
    await sleep(1200);
    const before = await counts("Before");
    await editPast(/arameter binding/, /arameter binding/);
    const value = page.getByRole("textbox", { name: "New Value", exact: true }).last();
    await value.fill("past");
    await value.press("Enter");
    await sleep(1200);
    await page.getByText("Accept draft").last().click();
    await until(() => page.getByText("Finalize…").count(), (count: number) => count > 0, "the edited history was not offered for finalizing");
    await page.getByText("Finalize…").last().click();
    await page.getByText(/^New alternative/).last().click();
    await until(() => field("label").inputValue(), (text: string) => text === "past", "the alternative does not show the edited past");
    await until(() => nodes("Before"), list => list.length > 0, "the graph is not shown");
    await pick("Before");
    await page.keyboard.press("Delete");
    await until(() => counts("Before"), now => now !== before, "nothing was deleted in the alternative");
    const changed = await counts("Before");
    await switchLine("Main line");
    await expectCounts("Before", before);
    await until(() => field("label").inputValue(), (text: string) => text === "first", "the main line lost its value");
    await reloaded();
    await switchLine("Edited history");
    await expectCounts("Before", changed);
  },
  "13 a cancelled opening can be repeated": async () => {
    await open("?example=cap-open-ports");
    await menu("File", "Export Graph");
    const [download] = await Promise.all([page.waitForEvent("download"), execute()]);
    const graph = JSON.parse(readFileSync(await download.path(), "utf8"));
    const row = graph.graph.nodes.find((node: Any) => node.kind === "Piece");
    const nodes = Array.from({ length: 500 }, (_, index) => ({ ...row, id: { value: `m${index}` }, label: `m${index}`, position: { x: (index % 40) * 160, y: Math.floor(index / 40) * 120 } }));
    await open("?example=cap-open-ports");
    await importFile("large.json", Buffer.from(JSON.stringify({ ...graph, graph: { ...graph.graph, nodes, edges: [] } })));
    const holds = (total: number) => until(() => words("Before"), text => text.includes(total.toLocaleString("en-US")) || text.includes(String(total)), `${total} nodes are not shown`, 60_000);
    await holds(500);
    await until(() => button("After", "Apply to graph").isEnabled(), (enabled: boolean) => enabled, "nothing to apply", 60_000);
    await button("After", "Apply to graph").click();
    await holds(800);
    await until(() => page.getByText("Saved in this browser.").count(), (found: number) => found > 0, "the document was never saved", 60_000);
    await sleep(3000);
    const cancel = page.getByRole("button", { name: "Cancel", exact: true }).first(), reopen = page.getByRole("button", { name: /Reopen last document/ }).first();
    let cancelled = 0;
    const seen: string[] = [];
    for (const pause of [0, 100, 250, 500, 800, 1200]) {
      await page.reload({ waitUntil: "commit" });
      await cancel.waitFor({ timeout: 60_000 });
      await sleep(pause);
      if (!(await cancel.click({ timeout: 800 }).then(() => true, () => false))) {
        seen.push(`${pause}: opened before the click`);
        await holds(800);
        continue;
      }
      await until(() => page.getByRole("button", { name: "Cancel replay", exact: true }).count(), (count: number) => count === 0, "the cancelled opening never ended", 30_000);
      const again = page.getByRole("button", { name: "Try again", exact: true });
      const way = await Promise.race([reopen.waitFor({ timeout: 30_000 }).then(() => "reopened", () => ""), again.waitFor({ timeout: 30_000 }).then(() => "tried again", () => "")]);
      check(way !== "", `no way back after a cancel at ${pause} ms: ${(await alerts()).slice(0, 80)}`);
      if (way === "tried again") {
        await again.click();
        await holds(800);
        cancelled++;
        seen.push(`${pause}: ${way}`);
        continue;
      }
      seen.push(`${pause}: ${way}`);
      cancelled++;
      await reopen.click();
      await holds(800);
    }
    check(cancelled > 1, `only ${cancelled} openings could be cancelled: ${seen.join("; ")}`);
    return seen.join("; ");
    await holds(800);
    await reloaded();
    await holds(800);
  },
  "13 an apply right after a setting uses that setting": async () => {
    await open("?example=prune-stubs");
    await current("After", /Finished after 3 steps/);
    const before = await counts("Before");
    await press("Parameters", "Apply once");
    await current("After", /Finished after 1 step/);
    const once = await counts("After");
    check(once !== before, "one step changes nothing");
    const seen: string[] = [];
    for (const pause of [0, 0, 20, 60, 150, 400]) {
      await open("?example=prune-stubs");
      await current("After", /Finished after 3 steps/);
      const setting = await button("Parameters", "Apply once").elementHandle(), apply = await button("After", "Apply to graph").elementHandle();
      await page.evaluate(([first, second, wait]: [HTMLElement, HTMLElement, number]) => {
        first.click();
        if (wait === 0) second.click();
        else setTimeout(() => second.click(), wait);
      }, [setting, apply, pause]);
      const outcome = await until(async () => {
        const [graph, told] = [await counts("Before"), await alerts()];
        return graph !== before && graph !== "?" ? graph : told.length > 0 ? `told: ${told}` : "";
      }, (value: string) => value !== "", `a click ${pause} ms after the setting was dropped without a word`, 30_000);
      check(outcome === once, `a click ${pause} ms after the setting: ${before} became ${outcome}, not ${once}`);
      seen.push(`${pause}: ${outcome.slice(0, 60)}`);
    }
    return seen.join("; ");
  },
  "13 a long session is loaded again": async () => {
    await open("?example=cap-open-ports");
    const edits = Number(process.env.E2E_EDITS ?? 300);
    const limit = field("Step limit");
    for (let index = 1; index <= edits; index++) {
      await limit.fill(String(1000 + index));
      await limit.press("Enter");
      if (index % 5 === 0) await until(() => limit.inputValue(), (value: string) => value === String(1000 + index), `edit ${index} was not taken`);
      if (index % 5 === 0) {
        await pick("Before");
        await menu("Actions", "Patch Nodes…");
        await execute({ Field: "Name", Value: `n${index}` });
        await expectNode("Before", new RegExp(`^n${index},`));
      }
    }
    check(!/refused|too large/i.test(await alerts()), `a long session reported: ${await alerts()}`);
    await sleep(4000);
    const started = Date.now();
    await reloaded();
    await until(() => limit.inputValue(), (value: string) => value === String(1000 + edits), `${edits} edits were lost over a reload`, 90_000);
    await expectNode("Before", new RegExp(`^n${edits - (edits % 5)},`));
    return `${edits} edits: ${Date.now() - started} ms`;
  },
  "13 an alternative keeps its own graph": async () => {
    await open("?example=cap-open-ports");
    await historyAction("Create Alternative");
    await until(() => page.getByRole("treeitem").filter({ hasText: /Main line/ }).filter({ hasText: /Switch/ }).count(), (count: number) => count > 0, "no alternative was created");
    await button("After", "Apply to graph").click();
    await expectCounts("Before", "6/3");
    await switchLine("Main line");
    await expectCounts("Before", "4/1");
    await switchLine("Alternative");
    await expectCounts("Before", "6/3");
    await switchLine("Main line");
    await expectCounts("Before", "4/1");
    await reloaded();
    await expectCounts("Before", "4/1");
    await switchLine("Alternative");
    await expectCounts("Before", "6/3");
    check(!/refused|failed|error/i.test(await alerts()), `switching reported: ${await alerts()}`);
  },
  "13 past graph change": async () => {
    await open("?example=cap-open-ports");
    await button("After", "Apply to graph").click();
    await expectCounts("Before", "6/3");
    await editPast(/Create node/, /Create node "c-3"/);
    const label = page.getByRole("textbox", { name: "Label", exact: true }).last();
    await label.fill("Renamed");
    await label.press("Enter");
    await acceptPast();
    await expectNode("Before", /Renamed/);
    await expectCounts("Before", "6/3");
    await reloaded();
    await expectNode("Before", /Renamed/);
  },
  "13 withdraw a past graph change": async () => {
    await open("?example=cap-open-ports");
    await button("After", "Apply to graph").click();
    await expectCounts("Before", "6/3");
    await editPast(/Create node/, /Create edge "e-4"/, "Withdraw");
    await acceptPast();
    await expectCounts("Before", "6/2");
    await reloaded();
    await expectCounts("Before", "6/2");
  },
  async "01 boot demo"() { await boot(EXAMPLES[0]); },
  async "01 boot prune-stubs"() { await boot(EXAMPLES[1]); },
  async "01 boot cap-open-ports"() { await boot(EXAMPLES[2]); },
  async "01 boot grow-chain"() { await boot(EXAMPLES[3]); },
  async "01 picker Oscillates"() { await inPicker("Oscillates", /Cycle/); },
  async "01 picker Blank rule"() { await inPicker("Blank rule", /./); },
  async "01 palette Oscillates runs to a cycle"() { await viaPalette("Oscillates", /Cycle: from step/); },
  async "01 palette Blank rule"() { await viaPalette("Blank rule", /./); return words("After"); },
  async "01 url oscillating"() {
    await open("?example=oscillating");
    await expectWords("After", /Cycle: from step/);
  },
  async "01 picker switch demo to every example"() {
    await open();
    for (const example of EXAMPLES.slice(1)) {
      await open();
      await choose(example.name);
      await current("After", example.after);
    }
  },
  async "01 picker switch Cap open ports to Grow a chain"() {
    await open();
    await choose("Cap open ports");
    await choose("Grow a chain");
    await current("After", /Stopped at the step limit of 8/);
  },
  async "02 next, previous and all matches"() {
    await open();
    await expectWords("Before", /^2 matches$/);
    for (const [name, label] of [["Next match", "Match 1 of 2"], ["Next match", "Match 2 of 2"], ["Previous match", "Match 1 of 2"], ["Show all matches", "2 matches"]]) {
      await press("Before", name);
      await expectWords("Before", new RegExp(`^${label}$`));
    }
    check((await nodes("Before")).every(node => !/selected match/.test(node)), "a match stays selected after Show all matches");
  },
  async "02 previous step, next step, show result"() {
    await open("?example=prune-stubs");
    for (const [name, step, size] of [["Previous step", 2, "2/1"], ["Previous step", 1, "3/2"], ["Previous step", 0, "4/3"], ["Next step", 1, "3/2"], ["Show result", 3, "1/0"]] as const) {
      await press("After", name);
      await expectWords("After", new RegExp(`Step ${step} of 3`));
      await expectCounts("After", size);
    }
    await press("After", "Run again");
    await current("After", /Finished after 3 steps/);
  },
  async "02 cancel preview and run again"() {
    await open("?example=grow-chain");
    await commit("Step limit", "4000");
    await press("After", "Cancel preview");
    await until(() => button("After", "Cancel preview").isEnabled(), enabled => enabled === false, "cancel did not end the run");
    const stopped = await words("After");
    await press("After", "Run again");
    await until(() => words("After"), value => value !== stopped, "run again changed nothing");
    return stopped;
  },
  async "03 apply, undo, redo"() {
    await open("?example=prune-stubs");
    await press("After", "Apply to graph");
    await expectCounts("Before", "1/0");
    await undo();
    await expectCounts("Before", "4/3");
    await redo();
    await expectCounts("Before", "1/0");
    await menu("Edit", "Undo");
    await expectCounts("Before", "4/3");
  },
  async "03 apply unfinished result anyway"() {
    await open("?example=grow-chain");
    await press("After", "Apply unfinished result anyway");
    await expectCounts("Before", "9/8");
    await undo();
    await expectCounts("Before", "1/0");
  },
  async "04 drag a working node, undo"() {
    await open();
    await commit("Step limit", "77");
    await until(() => page.getByText("Saved in this browser.").count(), (count: number) => count > 0, "the document was never saved");
    await sleep(1000);
    const before = await image("Before");
    await drag(await spot("Before", ORPHAN), await spot("Before", [560, 0]));
    check((await difference(before, await image("Before"))) > 0.01, "dragging moved nothing");
    await undo();
    await page.mouse.click(560, 905);
    await page.mouse.move(700, 15);
    await until(async () => difference(before, await image("Before")), value => value < 0.01, "undo did not move the node back");
  },
  async "04 delete a selected working node, undo"() {
    await open();
    await page.mouse.click(...await spot("Before", ORPHAN));
    await sleep(700);
    await page.keyboard.press("Delete");
    await expectCounts("Before", "8/6");
    await undo();
    await expectCounts("Before", "9/6");
  },
  async "04 add a working node by menu, undo"() {
    await open();
    await menu("Create", "Add Node…");
    await execute({ "Name (empty: the new id)": "added-by-e2e" });
    await expectNode("Before", /^added-by-e2e,/);
    await expectCounts("Before", "10/6");
    await undo();
    await expectCounts("Before", "9/6");
  },
  async "04 change a property of the selected node, undo"() {
    await open();
    await pick("Before");
    await menu("Actions", "Patch Nodes…");
    await execute({ Field: "Name", Value: "renamed-by-e2e" });
    await expectNode("Before", /^renamed-by-e2e,/);
    await undo();
    await until(() => nodes("Before"), list => !list.some(node => /renamed-by-e2e/.test(node)), "undo kept the new name");
  },
  async "04 draw an edge that closes a loop, undo"() {
    await open("?example=cap-open-ports");
    const before = await image("Before");
    await drag([428, 861], [165, 861]);
    await expectCounts("Before", "4/2");
    check((await connections("Before")).some(edge => /^lid · out → c · in/.test(edge)), "the loop is not listed");
    check((await difference(before, await image("Before"))) > 0.002, "the loop is not drawn");
    await undo();
    await expectCounts("Before", "4/1");
  },
  async "04 draw a second edge into one port, undo"() {
    await open("?example=cap-open-ports");
    await drag([270, 621], [325, 861]);
    await expectCounts("Before", "4/2");
    const edges = await connections("Before");
    check(["c · out → lid · in", "a · out → lid · in"].every(wanted => edges.some(edge => edge.startsWith(wanted))), `an edge was replaced: ${edges.join(" | ")}`);
    await undo();
    await expectCounts("Before", "4/1");
  },
  async "05 draw an edge between rule ports, undo"() {
    await open("?example=cap-open-ports");
    await drag([829, 329], [948, 249]);
    await until(() => connections(RIGHT), list => list.some(edge => /^p: Piece · \*out → c: Cap · \*in/.test(edge)), "no edge was created on the right side");
    await undo();
    await until(() => connections(RIGHT), list => list.length === 1, "undo kept the edge");
  },
  async "04 rule from one selected node, undo"() {
    await open();
    await pick("Before");
    await press("Before", "Create rule from selection");
    await expectCounts(LEFT, "1/0").catch(async error => { throw new Error(`${error.message}; alert: ${await alerts()}`); });
    await undo();
    await expectCounts(LEFT, "2/1");
  },
  async "04 rule from select all, undo"() {
    await open("?example=cap-open-ports");
    await selectAll("Before");
    await press("Before", "Create rule from selection");
    await expectCounts(LEFT, "4/1");
    await undo();
    await until(() => counts(LEFT), value => value !== "4/1", "undo kept the generated rule");
  },
  async "05 add rule node on the left, undo"() {
    await open();
    await press(LEFT, "Add rule node");
    await expectCounts(LEFT, "3/1");
    await expectCounts(RIGHT, "3/1");
    await expectNode(RIGHT, /^n: .*kept:/);
    await undo();
    await expectCounts(LEFT, "2/1");
  },
  async "05 add rule node on the right, undo"() {
    await open();
    await press(RIGHT, "Add rule node");
    await expectNode(RIGHT, /created:/);
    await expectCounts(LEFT, "2/1");
    await undo();
    await expectCounts(RIGHT, "2/1");
  },
  async "05 add connected node (one node selected)"() {
    await open();
    await pick(LEFT);
    await press(LEFT, "Add connected node");
    await expectCounts(LEFT, "3/2").catch(async error => { throw new Error(`${error.message}; alert: ${await alerts()}`); });
    await undo();
    await expectCounts(LEFT, "2/1");
  },
  async "05 connect selected nodes"() {
    await open();
    await press(LEFT, "Add rule node");
    await expectCounts(LEFT, "3/1");
    await panel(LEFT).getByRole("application", { name: CANVAS[LEFT] }).getByRole("application").focus();
    for (const key of ["Escape", "ArrowRight", "Enter", "ArrowRight", "ArrowRight", "Shift+Enter"]) { await page.keyboard.press(key); await sleep(100); }
    await press(LEFT, "Connect selected nodes");
    await expectCounts(LEFT, "3/2").catch(async error => { throw new Error(`${error.message}; alert: ${await alerts()}`); });
  },
  async "05 role delete (one node selected)"() { await role("Delete", /deleted:/); },
  async "05 role create (one node selected)"() {
    await open();
    await pick(LEFT);
    await press(LEFT, "Create");
    await expectCounts(LEFT, "1/0");
    await expectNode(RIGHT, /created:/);
    await undo();
    await expectCounts(LEFT, "2/1");
  },
  async "05 role forbid (one node selected)"() { await role("Forbid", /forbidden:/); },
  async "05 role keep after role delete (select all)"() {
    await open();
    await selectAll(LEFT);
    await press(LEFT, "Delete");
    await expectNode(LEFT, /deleted:/);
    await selectAll(LEFT);
    await press(LEFT, "Keep");
    await until(() => nodes(LEFT), list => list.length === 2 && list.every(node => /kept:/.test(node)), "Keep did not restore the role");
  },
  async "05 role delete and forbid (select all), undo"() {
    for (const [name, mark] of [["Delete", /deleted:/], ["Forbid", /forbidden:/]] as const) {
      await open();
      await selectAll(LEFT);
      await press(LEFT, name);
      await expectNode(LEFT, mark);
      await undo();
      await until(() => nodes(LEFT), list => list.length === 2 && list.every(node => /kept:/.test(node)), "undo did not restore the roles");
    }
  },
  async "05 rule text stays well formed when everything is forbidden"() {
    await open();
    await selectAll(LEFT);
    await press(LEFT, "Forbid");
    const text = await until(jack, value => /NOT EXISTS/.test(value), "rule text did not follow");
    check(!/MATCH\s+WHERE[^\n]*\s+WHERE/.test(text), `malformed rule text: ${text.replace(/\s+/g, " ")}`);
  },
  async "05 remove from the rule (one node selected)"() {
    await open();
    await pick(LEFT);
    await press(LEFT, "Remove from the rule");
    await expectCounts(LEFT, "1/0");
  },
  async "05 delete by key, undo"() {
    await open();
    await pick(LEFT);
    await page.keyboard.press("Delete");
    await expectCounts(LEFT, "1/0");
    await undo();
    await expectCounts(LEFT, "2/1");
  },
  async "05 rename variable"() {
    await open();
    await pick(LEFT);
    await menu("Edit", "Name…");
    await execute({ Name: "zed" });
    await expectNode(LEFT, /^zed:/).catch(async error => { throw new Error(`${error.message}; alert: ${await alerts()}`); });
  },
  async "05 change kind"() {
    await open();
    await pick(LEFT);
    await menu("Edit", "Kind…");
    await execute({ Kind: "Capsule" });
    await expectNode(LEFT, /: Capsule,/).catch(async error => { throw new Error(`${error.message}; alert: ${await alerts()}`); });
  },
  async "05 add port"() {
    await open();
    await pick(LEFT);
    await menu("Edit", "Add port…");
    await execute({ Name: "extra" });
    await until(() => snapshot(LEFT), value => /extra/.test(value), "no new port").catch(async error => { throw new Error(`${error.message.slice(0, 40)}; alert: ${await alerts()}`); });
  },
  async "05 drag a rule node, undo"() {
    await open();
    await commit("Condition", "a.name = 'dragged'");
    await until(() => page.locator("body").innerText(), value => value.includes("Saved in this browser."), "never saved");
    await sleep(1500);
    const right = await image(RIGHT);
    await drag(await spot(LEFT, [0, -12]), await spot(LEFT, [20, -60]));
    check((await difference(right, await image(RIGHT))) > 0.003, "the right canvas did not follow the drag");
    await undo();
    await until(async () => difference(right, await image(RIGHT)), value => value < 0.003, "undo did not move the node back");
  },
  async "05 shortcuts Shift+D and Shift+N"() {
    await open();
    await pick(LEFT);
    await page.keyboard.press("Shift+D");
    await expectNode(LEFT, /deleted:/);
    await page.keyboard.press("Shift+N");
    await execute();
    await expectCounts(LEFT, "3/1");
  },
  async "05 After follows a rule edit"() {
    await open();
    await press(LEFT, "Add rule node");
    await current("After");
  },
  async "06 parameter value updates After"() {
    await open();
    await commit("label", "renamed-core");
    await current("After", /Finished/);
  },
  async "06 strategy choices"() {
    await open("?example=prune-stubs");
    await press("Parameters", "Apply once");
    await current("After", /Finished after 1 step/);
    await press("Parameters", "Apply to all matches at once");
    await current("After", /Finished/);
    await press("Parameters", "Repeat until no match remains");
    await current("After", /Finished after 3 steps/);
  },
  async "06 strategy choices expose their state"() {
    await open();
    const exposed = await button("Parameters", "Apply once").evaluate((node: Element) => ["aria-pressed", "aria-checked", "aria-selected"].some(name => node.hasAttribute(name)));
    check(exposed, "strategy buttons draw a radio dot but carry no aria-pressed or aria-checked");
  },
  async "06 valid condition updates matches and After"() {
    await open();
    await commit("Condition", "a.name = 't_f0_b_c0'");
    await expectWords("Before", /^1 match$/);
    await current("After", /Finished after 1 step/);
  },
  async "06 invalid condition gives a clear message"() {
    await open();
    await commit("Condition", "a.name =");
    await expectWords("After", /cannot run: Condition: the expression is not finished/);
  },
  async "06 valid step limit"() {
    await open("?example=grow-chain");
    await commit("Step limit", "5");
    await current("After", /step limit of 5/);
  },
  async "06 invalid limits give a clear message"() {
    for (const [name, value] of [["Step limit", "0"], ["Step limit", "2.5"], ["Size limit", "0"], ["Match limit", "-1"]]) {
      await open();
      await commit(name, value);
      const text = await until(alerts, value => value.length > 0, `${name}=${value} was silent`);
      check(!/rule canvases/.test(text) && /limit|number|whole/i.test(text), `${name}=${value} says: ${text.slice(0, 140)}`);
    }
  },
  async "06 add text, number and switch parameters"() {
    await open();
    for (const [kind, name] of [["text", "extra"], ["number", "count"], ["switch", "flag"]]) {
      await commit(`Add parameter (${kind})`, name);
      await until(() => snapshot("Parameters"), value => value.includes(`text: ${name}`), `no parameter ${name}`);
    }
  },
  async "06 duplicate or invalid parameter name is refused"() {
    for (const name of ["label", "1 bad name"]) {
      await open();
      await commit("Add parameter (text)", name);
      await until(alerts, value => /already used or is not a plain name/.test(value), `${name} was accepted silently`);
    }
  },
  async "06 change a parameter value"() {
    await open();
    await commit("Add parameter (text)", "extra");
    await until(() => field("extra").count(), count => count === 1, "no parameter field");
    await commit("extra", "hello");
    await until(() => field("extra").inputValue(), value => value === "hello", "value not kept");
    await undo();
    await until(() => field("extra").inputValue(), value => value !== "hello", "undo kept the value");
  },
  async "06 removing a used parameter names it"() {
    await open();
    await press("Parameters", "Remove parameter");
    await expectWords("After", /cannot run: The rule uses the parameter .label, which does not exist/);
  },
  async "07 typed valid expression previews"() {
    await expression("a.name = 't_f0_b_c0'");
    await expectWords("Before", /^1 match$/);
    check((await field("Condition").inputValue()) === "a.name = 'b'", "typing alone already saved the rule");
  },
  async "07 typed invalid expression is marked"() {
    await expression("a.name = = )");
    await until(() => snapshot("Expression"), value => /\[error\] Cannot be read here/.test(value), "no diagnostic");
  },
  async "07 completion"() {
    await expression("a.na");
    await page.keyboard.press("Control+Space");
    await sleep(700);
    await page.keyboard.press("Tab");
    await until(() => panel("Expression").getByRole("textbox").inputValue(), value => value === "a.name", "Tab did not complete");
  },
  async "07 completion list is exposed to assistive technology"() {
    await expression("a.na");
    await page.keyboard.press("Control+Space");
    await sleep(700);
    await page.screenshot({ path: join(output, "completion.png") });
    check(await page.getByRole("option", { name: /name/ }).count(), "the popup is drawn but no option or listbox is in the accessibility tree");
  },
  async "07 commit and revert"() {
    await expression("a.name = 't_f0_b_c0'");
    await menu("Edit", "Save expression");
    await until(() => field("Condition").inputValue(), value => value === "a.name = 't_f0_b_c0'", "save did not write the rule");
    await expression("a.name = 'zzz'", false);
    await menu("View", "Discard changes");
    await until(() => panel("Expression").getByRole("textbox").inputValue(), value => value === "a.name = 't_f0_b_c0'", "discard did not revert");
  },
  async "07 expression editor is labelled and offers save and revert"() {
    await expression("a.name = 'b'");
    check(await panel("Expression").getByRole("textbox", { name: /Condition/ }).count(), `the editor is named ${/textbox "[^"]*"/.exec(await snapshot("Expression"))?.[0]}`);
    check(await panel("Expression").getByRole("button", { name: /Save/ }).count(), "no save or revert control in the window");
  },
  async "08 edit survives reload"() {
    await open();
    await commit("Condition", "a.name = 'kept'");
    await sleep(2500);
    await page.reload();
    await ready();
    await until(() => field("Condition").inputValue(), value => value === "a.name = 'kept'", "edit lost on reload");
  },
  async "08 an example link keeps the saved document"() {
    await open("?example=prune-stubs");
    await expectCounts("Before", "4/3");
    await open();
    await commit("Condition", "a.name = 'mine'");
    await sleep(2500);
    await page.goto(`${base}/?example=prune-stubs`);
    await ready();
    await expectCounts("Before", "9/6");
    await until(() => field("Condition").inputValue(), value => value === "a.name = 'mine'", "the saved rule was replaced");
  },
  async "08 new document"() {
    await open();
    await commit("Condition", "a.name = 'old'");
    await until(() => page.locator("body").innerText(), value => value.includes("Saved in this browser."), "never saved");
    await page.getByRole("button", { name: "New document", exact: true }).click();
    await until(() => field("Condition").inputValue(), value => value === "a.name = 'b'", "new document kept the edit", 30_000);
  },
  async "08 download backup"() {
    await open();
    await commit("Condition", "a.name = 'backup'");
    const [download] = await Promise.all([page.waitForEvent("download"), page.getByRole("button", { name: "Download backup", exact: true }).first().click()]);
    const size = readFileSync(await download.path()).length;
    check(size > 0, "empty backup");
    return `${download.suggestedFilename()} ${size} bytes`;
  },
  async "09 export and import round trip"() {
    await open("?example=prune-stubs");
    await menu("File", "Export Graph");
    const [download] = await Promise.all([page.waitForEvent("download"), execute()]);
    const buffer = readFileSync(await download.path()), original = await nodes("Before");
    JSON.parse(buffer.toString("utf8"));
    await open();
    await importFile(download.suggestedFilename(), buffer);
    await expectCounts("Before", "4/3");
    check((await nodes("Before")).map(node => node.split(",")[0]).join() === original.map(node => node.split(",")[0]).join(), "node names changed in the round trip");
    await undo();
    await expectCounts("Before", "9/6");
    return `${download.suggestedFilename()} ${buffer.length} bytes`;
  },
  async "09 broken import is refused"() {
    await open();
    await importFile("bad.json", Buffer.from("{nope"));
    await until(alerts, value => /cannot be read/.test(value), "no message");
    await expectCounts("Before", "9/6");
  },
  async "10 German has no English"() {
    await open("?example=demo", { locale: "de-DE" });
    const text = await page.locator("body").ariaSnapshot();
    const english = ["Add rule node", "Apply to graph", "Next match", "Step limit", "Parameters\"", "Before\"", "After\"", "Rule text", "Keep\"", "Run again", "not connected"].filter(word => text.includes(word));
    check(english.length === 0, `English in the German UI: ${english.join(", ")}`);
    await page.screenshot({ path: join(output, "german.png") });
  },
  async "10 German refusal messages"() {
    await open("", { locale: "de-DE" });
    const limit = panel("Parameter").getByRole("spinbutton", { name: "Schrittlimit" });
    await limit.fill("0");
    await limit.press("Enter");
    const refused = await until(alerts, value => value.length > 0, "no refusal");
    check(!/not available|could not/.test(refused), `German alert carries English: ${refused.slice(0, 160)}`);
    await open("", { locale: "de-DE" });
    const name = panel("Parameter").getByRole("textbox", { name: "Parameter hinzufügen (Text)" });
    await name.fill("label");
    await name.press("Enter");
    const text = await until(alerts, value => value.length > 0, "no refusal");
    check(!/That name|already used/.test(text), `German alert carries English: ${text.slice(0, 160)}`);
  },
  async "10 English has no German"() {
    await open();
    const text = await page.locator("body").ariaSnapshot();
    const german = ["Vorher", "Nachher", "Regel", "Knoten", "Treffer", "Schritt", "Behalten", "Hinzufügen"].filter(word => text.includes(word));
    check(german.length === 0, `German in the English UI: ${german.join(", ")}`);
  },
  async "11 viewer shows the same rule"() {
    await open();
    await commit("Condition", "a.name = 'viewed'");
    await sleep(1500);
    await page.getByRole("button", { name: /^Viewer/ }).click();
    await until(() => panel("Text").getByRole("textbox").inputValue(), value => value.includes("a.name = 'viewed'"), "viewer rule differs", 30_000);
    await expectCounts("Rule left side", "2/1");
    await expectCounts("Rule right side", "2/1");
    await page.screenshot({ path: join(output, "viewer.png") });
  },
  async "12 size 1600x1000"() { await size(1600, 1000); },
  async "12 size 820x1180"() { await size(820, 1180); },
  async "12 size 390x844"() { await size(390, 844, { isMobile: true, hasTouch: true }); },
  async "14 timing"() {
    const started = Date.now();
    await open();
    await current("After");
    timings.bootToResultMs = Date.now() - started - 1500;
    for (const [key, name, value] of [["conditionEditToAfterMs", "Condition", "a.name ="], ["parameterEditToAfterMs", "label", "timed"]] as const) {
      await open();
      timings[key] = await settle(name, value);
      await current("After", /Finished|cannot run/);
    }
    return JSON.stringify(timings);
  },
};

async function boot(example: (typeof EXAMPLES)[number]): Promise<void> {
  await open(`?example=${example.id}`);
  check((await picker().innerText()).trim() === example.name, "picker names another example");
  await expectCounts("Before", example.before);
  await current("After", example.after);
}

async function expression(text: string, fresh = true): Promise<void> {
  if (fresh) await open();
  await page.getByRole("tab", { name: "Expression" }).click();
  await panel("Expression").getByRole("textbox").focus();
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type(text, { delay: 40 });
  await sleep(1200);
}

async function importFile(name: string, buffer: Buffer): Promise<void> {
  const chooser = page.waitForEvent("filechooser");
  await menu("File", /Import Graph/);
  await (await chooser).setFiles({ name, mimeType: "application/json", buffer });
}

async function size(width: number, height: number, extra: Any = {}): Promise<void> {
  await open("", { viewport: { width, height }, ...extra });
  await page.screenshot({ path: join(output, `size-${width}x${height}.png`) });
  const missing: string[] = [];
  for (const [label, locator, top, item] of [["example picker", picker(), "Actions", "Example…"], ["Viewer switch", page.getByRole("button", { name: /^Viewer/ }), "File", "View with…"]] as const) {
    const box = (await locator.count()) ? await locator.boundingBox() : null;
    if (box && box.x + box.width <= width + 1) continue;
    await page.getByText("Menu", { exact: true }).first().click();
    await sleep(400);
    await page.getByRole("menuitem", { name: top }).first().click();
    await sleep(500);
    if (!(await page.getByRole("menu").filter({ hasText: item }).count())) missing.push(label);
    await page.keyboard.press("Escape");
    await page.keyboard.press("Escape");
    await sleep(300);
  }
  for (const tab of ["Before", "After", "Parameters"]) {
    await page.getByRole("tab", { name: tab, exact: true }).click().catch(() => missing.push(`tab ${tab}`));
    await sleep(500);
    await page.screenshot({ path: join(output, `size-${width}x${height}-${tab}.png`) });
  }
  const clipped = await panel("Parameters").evaluate((root: Element) => [...root.querySelectorAll("button[aria-label]")].filter(node => node.getBoundingClientRect().right > innerWidth + 1).map(node => node.getAttribute("aria-label")));
  if (clipped.length) missing.push(`clipped: ${clipped.join(", ")}`);
  check(missing.length === 0, `not reachable: ${missing.join("; ")}`);
}

const filters = process.argv[2]?.split(",");
const results: { name: string; ok: boolean; ms: number; note: string }[] = [];
const crashes: string[] = [];
for (const [name, run] of Object.entries(scenarios)) {
  if (filters && !filters.some(filter => name.includes(filter))) continue;
  scenario = name;
  for (let attempt = 1; ; attempt++) {
    const started = Date.now();
    try {
      const note = await run();
      results.push({ name, ok: true, ms: Date.now() - started, note: note ?? "" });
    } catch (error) {
      if (!browser.isConnected() && attempt < 3) {
        crashes.push(name);
        continue;
      }
      results.push({ name, ok: false, ms: Date.now() - started, note: (error as Error).message.split("\n")[0].slice(0, 400) });
      await page?.screenshot({ path: join(output, `FAIL-${name.replace(/[^a-z0-9]+/gi, "-")}.png`) }).catch(() => undefined);
    }
    break;
  }
  const result = results.at(-1)!;
  console.log(`${result.ok ? "ok  " : "FAIL"} ${name} ${result.ms} ms ${result.note}`);
}
await browser.close();
const summary = { results, timings, crashes, consoleErrors: [...hygiene.consoleErrors], pageErrors: [...hygiene.pageErrors], external: [...hygiene.external], failedResponses: [...hygiene.failedResponses] };
writeFileSync(join(output, filters ? "results-filtered.json" : "results.json"), JSON.stringify(summary, null, 1));
console.log(JSON.stringify({ passed: results.filter(result => result.ok).length, failed: results.filter(result => !result.ok).length, ...summary, results: undefined }, null, 1));
process.exit(results.every(result => result.ok) && !hygiene.consoleErrors.size && !hygiene.pageErrors.size && !hygiene.external.size ? 0 : 1);
