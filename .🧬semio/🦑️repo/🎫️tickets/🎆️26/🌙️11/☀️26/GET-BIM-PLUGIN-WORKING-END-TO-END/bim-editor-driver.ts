/** 🎮️ The hands and eyes of the browser acceptance scripts on the BIM editor: real pointer and key input on visible controls, readings from the page, pictures of the windows and the
 * drawing of the reference house (`HOUSE`) from an empty model. It takes any Playwright-shaped page, so the scripts that use it are tested with a fake one. */
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { installProbe, messageBytes } from "./bim-editor-speed.ts";
import { HOUSE, calibrate, shownNumber, type Box, type Counts, type Effort, type Point } from "./bim-model-from-scratch-plan.ts";

export const WINDOWS = { plan: "bim-edit-plan", world: "bim-edit-world", section: "bim-edit-section", sheet: "bim-edit-sheet", schedule: "bim-edit-schedule" } as const;
export type Window = keyof typeof WINDOWS;
const camel: Record<Window, string> = { plan: "bimEditPlan", world: "bimEditWorld", section: "bimEditSection", sheet: "bimEditSheet", schedule: "bimEditSchedule" };
/** 🖼️ The share of pixels two pictures of one window may differ in and still show the same drawing. */
export const SAME = 0.0005;

/** 🗣️ The words on the controls the scripts read by name, in the two languages of the shell: English, German. */
export const WORDS = {
  noExample: ["No example", "Kein Beispiel"],
  properties: ["Properties", "Eigenschaften"],
  inspection: ["Inspection", "Inspektion"],
  issues: ["Issues", "Hinweise"],
  outliner: ["Outliner", "Struktur"],
  building: ["Building", "Gebäude"],
  storey: ["Storey", "Geschoss"],
  createWallType: ["Create Wall type", "Wandtyp anlegen"],
  createSlabType: ["Create Slab type", "Deckentyp anlegen"],
  showEverything: ["Show everything again", "Wieder alles anzeigen"],
  endpoint: ["Endpoint", "Endpunkt"],
  cancel: ["Cancel", "Abbrechen"],
} as const;
export type Language = "en" | "de";
export type Word = keyof typeof WORDS;
export type Page = any;
export type Locator = any;
export type Driver = ReturnType<typeof createDriver>;

/** 🚀️ Starts the repository's browser with one page of the editor's size, with the message probe installed. */
export async function launchEditorPage(language: Language = "en"): Promise<{ browser: { close(): Promise<void> }; page: Page; errors: string[] }> {
  const workspace = process.cwd();
  const load = (path: string) => import(pathToFileURL(resolve(workspace, path)).href);
  const { repoPlaywrightBrowsersPath } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts");
  process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(workspace);
  const { browserLaunchOptionsV1, launchBrowserV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts");
  const browser = await launchBrowserV1(browserLaunchOptionsV1());
  const page = await browser.newPage({ viewport: { width: 1600, height: 1000 }, locale: language === "de" ? "de-DE" : "en-US", acceptDownloads: true });
  const errors: string[] = [];
  page.on("pageerror", (error: Error) => errors.push(error.message));
  await page.addInitScript(`(${installProbe})(${messageBytes}, false)`);
  return { browser, page, errors };
}

export function createDriver(page: Page, url: string, out: string, language: Language = "en") {
  const word = (key: Word): string => WORDS[key][language === "de" ? 1 : 0];
  let effort: Effort = { clicks: 0, keys: 0, wheel: 0 };
  let notes: string[] = [];
  let toPage: ((x: number, y: number) => Point) | null = null;
  const begin = () => { effort = { clicks: 0, keys: 0, wheel: 0 }; notes = []; };
  const note = (text: string) => { notes.push(text); };
  const expect = (holds: boolean, text: string) => { if (!holds) notes.push(text); };
  const settle = (ms = 800) => page.waitForTimeout(ms);
  const click = async (target: Locator | Point) => {
    effort.clicks += 1;
    if (Array.isArray(target)) await page.mouse.click(target[0], target[1]);
    else await target.click({ timeout: 20000 });
  };
  const clickWith = async (modifier: string, point: Point) => {
    await page.keyboard.down(modifier);
    try { await click(point); } finally { await page.keyboard.up(modifier); }
  };
  const doubleClick = async (point: Point) => { effort.clicks += 2; await page.mouse.dblclick(point[0], point[1]); };
  const rightClick = async (point: Point) => { effort.clicks += 1; await page.mouse.click(point[0], point[1], { button: "right" }); };
  const hover = async (point: Point) => { await page.mouse.move(point[0], point[1], { steps: 4 }); await settle(500); };
  const drag = async (from: Point, to: Point) => {
    effort.clicks += 1;
    await page.mouse.move(from[0], from[1]);
    await page.mouse.down();
    await page.mouse.move(to[0], to[1], { steps: 8 });
    await page.mouse.up();
    await settle(1200);
  };
  const rightDrag = async (from: Point, to: Point) => {
    effort.clicks += 1;
    await page.mouse.move(from[0], from[1]);
    await page.mouse.down({ button: "right" });
    await page.mouse.move(to[0], to[1], { steps: 8 });
    await page.mouse.up({ button: "right" });
    await settle(1200);
  };
  /** 🤏️ A finger held on one spot, as the browser's own input pipeline delivers it. */
  const longPress = async (point: Point) => {
    effort.clicks += 1;
    const session = await page.context().newCDPSession(page);
    await session.send("Emulation.setTouchEmulationEnabled", { enabled: true });
    await session.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x: point[0], y: point[1] }] });
    await settle(900);
    await session.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    await session.send("Emulation.setTouchEmulationEnabled", { enabled: false });
    await session.detach();
    await settle(600);
  };
  const press = async (key: string) => { effort.keys += 1; await page.keyboard.press(key); };
  const type = async (text: string) => { effort.keys += text.length; await page.keyboard.type(text); };
  const undo = async (times = 1) => { for (let index = 0; index < times; index += 1) await press("ControlOrMeta+z"); await settle(1500); };
  const visible = (locator: Locator): Promise<boolean> => locator.first().isVisible().catch(() => false);
  const surface = (window: Window): Locator => page.locator(`[data-surface-id^="window:"][data-surface-id$='"${WINDOWS[window]}"]']`).first();
  const frame = (window: Window): Locator => surface(window).locator("xpath=ancestor::*[@data-slot='window']");
  const node = (key: string): Locator => page.locator(`[data-ui-node-key="${key}"], [id$="/${key}"]`).first();
  const byId = (id: string): Locator => page.locator(`[id="${id}"]`).first();
  const tab = (window: Window): Locator => page.locator(`[data-slot="mode-dock-tab"][data-window-id="${WINDOWS[window]}"] [role="tab"]`).first();
  const show = async (window: Window) => {
    if (!(await visible(surface(window))) && (await tab(window).count()) > 0) await click(tab(window));
    await surface(window).waitFor({ state: "visible", timeout: 30000 });
  };
  const idle = async () => { await press("Escape"); await press("Escape"); };
  const panel = async (name: string, group?: string) => {
    const found = page.getByRole("tab", { name, exact: true }).or(page.getByText(name, { exact: true })).first();
    if (!(await visible(found)) && group) await click(page.getByText(group, { exact: true }).first());
    await click(found);
    await settle(400);
  };
  const properties = async () => {
    if (await visible(page.locator('[data-ui-node-key^="bim-properties."], [id*="/bim-properties."]').first())) return;
    await panel(word("properties"), word("inspection"));
  };
  const counts = async (): Promise<Counts> => {
    await idle();
    await properties();
    await settle();
    const rows: (readonly [string, string])[] = await page.locator('[data-ui-node-key^="bim-properties.summary."], [id*="/bim-properties.summary."]').evaluateAll((elements: HTMLElement[]) => elements.map((element) => [(element.getAttribute("data-ui-node-key") ?? element.id).split("bim-properties.summary.")[1]!.split("/")[0]!, element.innerText] as const));
    return Object.fromEntries(rows.filter(([kind]) => kind !== "empty" && kind !== "schema").map(([kind, text]) => [kind.split(".")[0]!, shownNumber(text.split("\n").at(-1) ?? "") ?? 0]));
  };
  const inferred = async (key: string): Promise<number | null> => {
    const row = node(`bim-properties.inferred.${key}`);
    await row.waitFor({ state: "attached", timeout: 30000 });
    return shownNumber((await row.innerText()).split("\n").at(-1) ?? "");
  };
  const selectedCount = async (): Promise<number> => {
    await properties();
    await settle();
    const texts: string[] = await page.locator('[data-ui-node-key^="bim-properties"], [id*="/bim-properties"]').allInnerTexts();
    const many = [...new Set(texts.join("\n").split("\n"))].flatMap((line) => /×\s*(\d+)/u.exec(line)?.[1] ?? []).map(Number);
    if (many.length) return many.reduce((sum, count) => sum + count, 0);
    return (await visible(node("bim-properties.name.input"))) ? 1 : 0;
  };
  const commandRow = async (id: string): Promise<Locator> => {
    const row = page.locator(`[id^="command."][id$=".${id}"]:not([id^="command.category."])`).first();
    if (await visible(row)) return row;
    const categories = page.locator('[id^="command.category."]:not([id$=".form"]):not([id$=".list"])');
    if ((await categories.count()) === 0) await click(byId("framework.category.command"));
    for (let index = 0; index < (await categories.count()) && !(await visible(row)); index += 1) await click(categories.nth(index));
    return row;
  };
  const action = async (window: Window, id: string, args: Record<string, string> = {}) => {
    await show(window);
    const row = page.locator(`[data-slot="window-action-pane"] [id="action.${id}"]:visible`).first();
    if (!(await visible(row))) await click(byId(`framework.window.${camel[window]}.engagement.toggle`));
    if (!(await visible(row))) {
      const categories = page.locator('[data-slot="window-action-pane"] [id^="action.category."]:visible');
      for (let index = 0; index < (await categories.count()) && !(await visible(row)); index += 1) await click(categories.nth(index));
    }
    await click((await visible(row)) ? row : await commandRow(id));
    for (const [argument, value] of Object.entries(args)) {
      const input = page.locator(`[id$=".${id}.arg.${argument}.input"], [id$=".${id}-${argument}"]`).first();
      if (!(await input.count())) { note(`${id} has no visible field for ${argument}`); continue; }
      await click(input);
      const option = page.getByRole("option", { name: value, exact: true }).first();
      if (await visible(option)) await click(option);
      else { await press("ControlOrMeta+a"); await type(value); await press("Tab"); }
    }
    const execute = page.locator(`[id$=".${id}.execute"], [id$=".${id}-execute"]`).first();
    if (await visible(execute)) await click(execute);
    await settle(1500);
  };
  const arm = async (key: string, window: Window = "plan") => {
    await show(window);
    await idle();
    await press(key);
    await settle(400);
    const step = frame(window).locator('[data-slot="window-tool-announcement"]');
    if ((await step.count()) && !(await step.first().innerText()).trim()) note(`key ${key} armed no tool the status line names`);
  };
  const enter = async (line: string, window: Window = "plan") => {
    const field = page.locator('[data-slot="window-search-body"] input:visible').first();
    if (!(await visible(field))) await click(byId(`framework.window.${camel[window]}.search.toggle`));
    await click(field);
    await type(line);
    await press("Enter");
    await settle();
  };
  const at = (x: number, y: number): Point => {
    if (!toPage) throw new Error("the plan is not calibrated: the outer walls were never found on screen");
    return toPage(x, y);
  };
  const within = async (window: Window, fx: number, fy: number): Promise<Point> => {
    const area = await surface(window).boundingBox();
    if (!area) throw new Error(`the ${window} window has no visible surface`);
    return [area.x + area.width * fx, area.y + area.height * fy];
  };
  /** 👻️ The window as it is, the pointer left where it is, for what follows it (ghosts, snap marks). */
  const underPointer = async (window: Window = "plan"): Promise<Buffer> => {
    await settle(600);
    return surface(window).screenshot();
  };
  /** 🖼️ The window with the pointer parked in its corner. */
  const picture = async (window: Window = "plan"): Promise<Buffer> => {
    await page.mouse.move(...(await within(window, 0.01, 0.99)));
    return underPointer(window);
  };
  const compare = async (before: Buffer, after: Buffer): Promise<{ share: number; box: Box | null }> => {
    if (before.equals(after)) return { share: 0, box: null };
    return page.evaluate(async ([first, second]: string[]) => {
      const pixels = async (data: string) => {
        const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
        const context = new OffscreenCanvas(image.width, image.height).getContext("2d")!;
        context.drawImage(image, 0, 0);
        return context.getImageData(0, 0, image.width, image.height);
      };
      const [left, right] = [await pixels(first!), await pixels(second!)];
      let minX = Infinity, minY = Infinity, maxX = -1, maxY = -1, differing = 0;
      for (let y = 0; y < right.height; y += 1) for (let x = 0; x < right.width; x += 1) {
        const index = (y * right.width + x) * 4;
        if (Math.abs(right.data[index]! - left.data[index]!) + Math.abs(right.data[index + 1]! - left.data[index + 1]!) + Math.abs(right.data[index + 2]! - left.data[index + 2]!) < 96) continue;
        if (y < right.height * 0.12 || y > right.height * 0.92) continue;
        differing += 1;
        minX = Math.min(minX, x); maxX = Math.max(maxX, x); minY = Math.min(minY, y); maxY = Math.max(maxY, y);
      }
      return { share: differing / (right.width * right.height), box: maxX < 0 ? null : { left: minX / right.width, top: minY / right.height, width: (maxX - minX) / right.width, height: (maxY - minY) / right.height } };
    }, [before.toString("base64"), after.toString("base64")]);
  };
  const same = async (before: Buffer, after: Buffer) => (await compare(before, after)).share <= SAME;
  const changes = async (before: Buffer, window: Window, what: string, look: (window: Window) => Promise<Buffer> = picture): Promise<Buffer> => {
    const after = await look(window);
    expect(!(await same(before, after)), `${what}: the ${window} window did not change`);
    return after;
  };
  const restores = async (before: Buffer, window: Window, what: string) => {
    expect(await same(before, await picture(window)), `${what}: the ${window} window does not show what it showed before`);
  };
  const download = async (name: string, run: () => Promise<void>): Promise<Buffer> => {
    const [file] = await Promise.all([page.waitForEvent("download", { timeout: 150000 }), run()]);
    const path = join(out, name);
    await file.saveAs(path);
    return readFile(path);
  };
  const chooseFile = async (path: string, run: () => Promise<void>) => {
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 60000 }), run()]);
    await chooser.setFiles(path);
  };
  const command = async (id: string) => click(await commandRow(id));
  /** ✂️ A picture of one part of a window, in shares of its size, the pointer left where it is. */
  const part = async (window: Window, left: number, top: number, right: number, bottom: number): Promise<Buffer> => {
    const [x, y] = await within(window, left, top);
    const [farX, farY] = await within(window, right, bottom);
    return page.screenshot({ clip: { x, y, width: farX - x, height: farY - y } });
  };
  /** ⏱️ The time from the release of the pointer to the first changed frame of a window, `null` when nothing changed within five seconds. */
  const visibleAfterRelease = async (window: Window, run: () => Promise<void>): Promise<number | null> => {
    await page.evaluate(`__bimSpeed.arm("pointerup", ${JSON.stringify([WINDOWS[window]])}, 5000, false)`);
    await run();
    const sample: { rows: { changeMs: number | null }[] } = await page.evaluate("__bimSpeed.pending");
    return sample.rows[0]?.changeMs ?? null;
  };
  /** 🔎️ What is wrong with the labels on screen: keys or placeholders shown instead of words, and words cut off without a title that holds them whole. */
  const audit = async (): Promise<void> => {
    const found: { raw: string[]; cut: string[] } = await page.evaluate(() => {
      const raw = new Set<string>(), cut = new Set<string>();
      const key = /\{\{?\w+\}?\}|\b(?:os|ui|bim|shell|framework|playground)\.[a-z][\w-]*(?:\.[\w-]+)+\b/u;
      for (const element of document.querySelectorAll<HTMLElement>("body *")) {
        if (element.getClientRects().length === 0 || element.closest("canvas, script, style")) continue;
        const own = [...element.childNodes].filter((child) => child.nodeType === 3).map((child) => child.textContent ?? "").join("").trim();
        for (const text of [own, element.getAttribute("aria-label") ?? "", element.getAttribute("title") ?? ""]) if (key.test(text)) raw.add(text.slice(0, 80));
        if (!own || element.scrollWidth <= element.clientWidth + 1 || element.closest("[title]")) continue;
        const style = getComputedStyle(element);
        if (style.overflowX === "hidden" || style.overflowX === "clip") cut.add(own.slice(0, 80));
      }
      return { raw: [...raw], cut: [...cut] };
    }, { audit: true });
    for (const text of found.raw) note(`untranslated (${language}): ${text}`);
    for (const text of found.cut) note(`cut off (${language}): ${text}`);
  };
  const ready = async () => { await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 300000 }); };
  const boot = async () => {
    await page.goto(`${url}/?example=house`, { waitUntil: "domcontentloaded", timeout: 120000 });
    await ready();
    await click(byId("playground.navbar.fixture"));
    await click(page.getByRole("option", { name: word("noExample"), exact: true }));
    await settle(3000);
    toPage = null;
    await show("plan");
  };
  const reload = async () => {
    await settle(5000);
    await page.reload({ waitUntil: "domcontentloaded", timeout: 120000 });
    await ready();
    await settle(5000);
    await show("plan");
  };
  const drawStoreys = async () => {
    await action("plan", "createEntity", { kind: word("building") });
    for (let index = 0; index < HOUSE.storeys; index += 1) await action("plan", "createEntity", { kind: word("storey") });
  };
  const chooseWallType = async () => {
    await arm("w");
    const offer = page.locator('[id*="bim.option.wall.type"]').or(page.getByText(word("createWallType"), { exact: true })).first();
    if (!(await visible(offer))) await click(byId("framework.window.bimEditPlan.utilityBar.unfold"));
    await click(offer);
    await settle(1500);
  };
  const drawOuterWalls = async () => {
    await idle();
    const before = await surface("plan").screenshot();
    await arm("w");
    for (const line of HOUSE.outer) await enter(line);
    await idle();
    await settle(1500);
    const area = await surface("plan").boundingBox();
    if (!area) throw new Error("the plan has no visible surface");
    const { box } = await compare(before, await surface("plan").screenshot());
    if (!box) throw new Error("drawing the outer walls changed nothing on the plan");
    toPage = calibrate({ left: area.x + box.left * area.width, top: area.y + box.top * area.height, width: box.width * area.width, height: box.height * area.height });
  };
  const drawInnerWalls = async () => {
    await arm("w");
    for (const [start, end] of HOUSE.inner) { await enter(start); await enter(end); await press("Escape"); await arm("w"); }
  };
  const placeOpenings = async () => {
    for (const [key, family, positions] of [["d", "door", HOUSE.doors], ["n", "window", HOUSE.windows]] as const) {
      await arm(key);
      const offer = page.locator(`[id*="bim.option.${family}.type"]`).first();
      if (await visible(offer)) await click(offer);
      await settle(1500);
      for (const [x, y] of positions) {
        const [px, py] = at(x, y);
        await page.mouse.move(px, py);
        await press("Space");
        await click([px, py]);
        await settle();
      }
    }
  };
  const house = async () => {
    await boot();
    await drawStoreys();
    await chooseWallType();
    await drawOuterWalls();
    await drawInnerWalls();
    await placeOpenings();
    await idle();
  };

  return {
    page, out, language, word, part, visibleAfterRelease, audit, begin, note, expect, get effort() { return effort; }, get notes() { return notes; },
    settle, click, clickWith, doubleClick, rightClick, rightDrag, longPress, hover, drag, press, type, undo, visible, surface, frame, node, byId, tab, show, idle, panel, properties, counts, inferred, selectedCount,
    commandRow, command, action, arm, enter, at, within, picture, underPointer, same, changes, restores, download, chooseFile, boot, reload, drawStoreys, chooseWallType, drawOuterWalls, drawInnerWalls, placeOpenings, house,
  };
}
