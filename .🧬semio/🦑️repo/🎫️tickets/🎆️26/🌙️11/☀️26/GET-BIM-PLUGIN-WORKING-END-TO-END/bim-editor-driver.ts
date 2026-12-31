/** 🎮️ The hands and eyes of the browser acceptance scripts on the BIM editor: real pointer and key input on visible controls, readings from the page, pictures of the windows and the
 * drawing of the reference house (`HOUSE`) from an empty model. It takes any Playwright-shaped page, so the scripts that use it are tested with a fake one. */
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { listenTo, type Heard } from "./bim-evidence.ts";
import { installProbe, messageBytes, readDue } from "./bim-editor-speed.ts";
import { pagesWindowSurface } from "./site/window-surface.mjs";
import { HOUSE, calibrate, shownNumber, type Box, type Counts, type Effort, type Point } from "./bim-model-from-scratch-plan.ts";
import { holdCamera } from "./bim-hold-camera.ts";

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
export async function launchEditorPage(language: Language = "en"): Promise<{ browser: { close(): Promise<void> }; page: Page; errors: string[]; heard: Heard }> {
  const workspace = process.cwd();
  const load = (path: string) => import(pathToFileURL(resolve(process.env.BIM_SOURCE_ROOT ?? workspace, path)).href);
  const { repoPlaywrightBrowsersPath } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts");
  process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(workspace);
  const { browserLaunchOptionsV1, launchBrowserV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts");
  const browser = await launchBrowserV1(browserLaunchOptionsV1());
  const page = await browser.newPage({ viewport: { width: 1600, height: 1000 }, locale: language === "de" ? "de-DE" : "en-US", acceptDownloads: true });
  const errors: string[] = [];
  page.on("pageerror", (error: Error) => errors.push(error.message));
  const heard = listenTo(page);
  await page.addInitScript(`(${installProbe})(${messageBytes}, false, ${readDue}, ${pagesWindowSurface})`);
  if (process.env.BIM_HOLD_CAMERA === "1") await holdCamera(page);
  return { browser, page, errors, heard };
}

export function createDriver(page: Page, url: string, out: string, language: Language = "en") {
  const word = (key: Word): string => WORDS[key][language === "de" ? 1 : 0];
  let effort: Effort = { clicks: 0, keys: 0, wheel: 0 };
  let notes: string[] = [];
  let toPage: ((x: number, y: number) => Point) | null = null;
  const begin = () => { effort = { clicks: 0, keys: 0, wheel: 0 }; notes = []; };
  const note = (text: string) => { notes.push(text); };
  const expect = (holds: boolean, text: string) => { if (!holds) notes.push(text); };
  const pace = Number(process.env.BIM_PACE ?? 1);
  const settle = (ms = 800) => page.waitForTimeout(ms * pace);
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
  const drag = async (from: Point, to: Point, beforeRelease?: () => Promise<void>) => {
    effort.clicks += 1;
    await page.mouse.move(from[0], from[1]);
    await page.mouse.down();
    try {
      await page.mouse.move(to[0], to[1], { steps: 8 });
      await beforeRelease?.();
    } finally { await page.mouse.up(); }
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
  const type = async (text: string) => { effort.keys += text.length; await page.keyboard.type(text, pace > 1 ? { delay: 60 * pace } : undefined); if (pace > 1) await settle(300); };
  const undo = async (times = 1) => { for (let index = 0; index < times; index += 1) await press("ControlOrMeta+z"); await settle(1500); };
  const visible = (locator: Locator): Promise<boolean> => locator.first().isVisible().catch(() => false);
  /** 🪟️ A window's surface, by the id of the current build or of the published one the upgrade starts from. */
  const surface = (window: Window): Locator => page.locator(pagesWindowSurface(WINDOWS[window])).first();
  const frame = (window: Window): Locator => surface(window).locator("xpath=ancestor::*[@data-slot='window']");
  const node = (key: string): Locator => page.locator(`[data-ui-node-key="${key}"], [id$="/${key}"]`).first();
  const byId = (id: string): Locator => page.locator(`[id="${id}"]`).first();
  const tab = (window: Window): Locator => page.locator(`[data-slot="mode-dock-tab"][data-window-id="${WINDOWS[window]}"] [role="tab"]`).first();
  const show = async (window: Window) => {
    if (!(await visible(surface(window))) && (await tab(window).count()) > 0) await click(tab(window));
    if (window === "sheet" && !(await visible(surface(window)))) {
      await click(byId("ui.menuBar.window"));
      await click(page.getByRole("menuitem", { name: /(^|\s)(Sheet|Blatt|Plan sheet|Planblatt)(\s|$)/u }).first());
      await settle(1500);
    }
    await surface(window).waitFor({ state: "visible", timeout: 30000 });
  };
  const idle = async () => { await press("Escape"); await press("Escape"); };
  const panel = async (name: string, group?: string) => {
    const shown = (text: string) => page.getByRole("tab", { name: text, exact: true }).or(page.locator('[data-slot="panel-tab-button"]').filter({ hasText: new RegExp(`^${text}$`, "u") })).locator("visible=true").first();
    const found = shown(name);
    if (!(await visible(found)) && group) { await click(shown(group)); await settle(400);  if (!(await visible(found))) return; }
    if ((await found.getAttribute("aria-selected")) !== "true") await click(found);
    await settle(400);
  };
  const properties = async () => {
    if (await visible(page.locator('[data-ui-node-key^="bim-properties."], [id*="/bim-properties."]').first())) return;
    await panel(word("properties"), word("inspection"));
  };
  /** 🔢️ The number of elements by kind from the summary in Properties, which shows only while nothing is selected; a selection (a new element is selected) is dropped first, outside the author's effort. */
  const counts = async (): Promise<Counts> => {
    await idle();
    if (process.env.BIM_COUNTS === "export") return exportedCounts();
    await properties();
    await settle();
    const summary = page.locator('[data-ui-node-key^="bim-properties.summary."], [id*="/bim-properties.summary."]').first();
    if (!(await visible(summary))) { const held = effort; effort = { ...effort }; await page.mouse.click(...(await within("plan", 0.96, 0.2))); await settle(1000); effort = held; }
    const rows: (readonly [string, string])[] = await page.locator('[data-ui-node-key^="bim-properties.summary."], [id*="/bim-properties.summary."]').evaluateAll((elements: HTMLElement[]) => elements.map((element) => [(element.getAttribute("data-ui-node-key") ?? element.id).split("bim-properties.summary.")[1]!.split("/")[0]!, element.innerText] as const));
    return Object.fromEntries(rows.filter(([kind]) => kind !== "empty" && kind !== "schema").map(([kind, text]) => [kind.split(".")[0]!, shownNumber(text.split("\n").at(-1) ?? "") ?? 0]));
  };
  /** 🔢️ The number of elements by kind read from a JSON export (`BIM_COUNTS=export`), for where the Properties summary cannot be reached, as while a library row is selected. */
  const exportedCounts = async (): Promise<Counts> => {
    const model: Record<string, unknown> = JSON.parse((await download("counts.json", () => action("plan", "exportModel", { format: "json" }))).toString("utf8"));
    await idle();
    const kind = (key: string): string => key.replace(/_/gu, "-").replace(/(x|ch|sh)es$/u, "$1").replace(/ies$/u, "y").replace(/s$/u, "");
    return Object.fromEntries(Object.entries(model).filter(([, value]) => typeof value === "object" && value !== null && !Array.isArray(value)).map(([key, value]) => [kind(key), Object.keys(value as object).length]).filter(([, count]) => (count as number) > 0));
  };
  const inferred = async (key: string): Promise<number | null> => {
    const row = node(`bim-properties.inferred.${key}`);
    await row.waitFor({ state: "attached", timeout: 30000 });
    return shownNumber((await row.innerText()).split("\n").at(-1) ?? "");
  };
  /** 🎯️ Picks the element that has the inferred value `key` at a page point; a press that hits something else is noted and repeated up to 4 pixels around it. */
  const pickWith = async (key: string, [x, y]: Point) => {
    for (const [dx, dy] of [[0, 0], [0, 2], [0, -2], [2, 0], [-2, 0], [0, 4], [0, -4], [4, 0], [-4, 0]] as const) {
      await idle();
      await click([x + dx, y + dy]);
      await settle(900);
      await properties();
      if (await node(`bim-properties.inferred.${key}`).waitFor({ state: "attached", timeout: 2500 }).then(() => true, () => false)) {
        if (dx || dy) note(`a press at the drawn element picked something else, ${Math.abs(dx + dy)} px beside it picked it`);
        return;
      }
    }
    throw new Error(`no press around ${Math.round(x)}, ${Math.round(y)} picks an element with ${key}`);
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
      await settle(400);
      const option = page.locator(`[role="option"][data-value="${value}"]`).or(page.getByRole("option", { name: value, exact: true })).first();
      const choice = (await input.getAttribute("role")) === "combobox";
      if (choice ? await option.waitFor({ state: "visible", timeout: 3000 }).then(() => true, () => false) : await option.count()) await click(option);
      else if (choice || await visible(page.getByRole("listbox").first())) { await press("Escape"); throw new Error(`${id} offers no ${value} for ${argument}`); }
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
  /** 🖱️ Gives a window the keyboard, so that tool keys reach it: no tool armed, then one click on its empty ground (its tab would leave the focus in the search field). The click drops the selection. */
  const focus = async (window: Window) => {
    await show(window);
    await idle();
    const point: Point = window === "world" ? [0.12, 0.3] : [0.96, 0.2];
    await click(await within(window, ...point));
    await settle(800);
  };
  /** ⌨️ The entry line is mounted by the first key typed while a tool runs; where it is not, the window's search toggle reaches it. */
  const enter = async (line: string, window: Window = "plan") => {
    const field = page.locator(`[id="${WINDOWS[window]}.entry"]:visible`).first();
    let rest = line;
    if (!(await visible(field))) {
      await type(line.slice(0, 1));
      if (await field.waitFor({ state: "visible", timeout: 2500 }).then(() => true, () => false)) {
        rest = line.slice(1);
        await settle(300);
        if (!(await visible(field))) note("the entry line vanished while the line was typed");
        else if (!(await field.inputValue()).startsWith(line.slice(0, 1))) {
          note("the entry line opened without the key that opened it");
          console.log(`[driver] the entry line opened without the key that opened it (typing ${JSON.stringify(line)})`);
          await press("ControlOrMeta+a");
          rest = line;
        }
      }
    }
    for (let tries = 0; rest === line && !(await field.evaluate((element: HTMLElement) => element === document.activeElement, undefined, { timeout: 500 }).catch(() => false)) && tries < 4; tries += 1) {
      await field.waitFor({ state: "visible", timeout: 1500 }).catch(() => undefined);
      if (!(await visible(field))) { await click(byId(`framework.window.${camel[window]}.search.toggle`)); await settle(500); }
      effort.clicks += 1;
      if (await field.click({ timeout: 2500 }).then(() => true, () => false)) break;
      if (tries === 3) throw new Error("the entry field cannot be reached");
    }
    await type(rest);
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
  const compare = async (before: Buffer, after: Buffer, dark = false, least = 96): Promise<{ share: number; box: Box | null }> => {
    if (before.equals(after)) return { share: 0, box: null };
    return page.evaluate(async ([first, second, dark, least]: string[]) => {
      const pixels = async (data: string) => {
        const image = await createImageBitmap(await (await fetch(`data:image/png;base64,${data}`)).blob());
        const context = new OffscreenCanvas(image.width, image.height).getContext("2d")!;
        context.drawImage(image, 0, 0);
        return context.getImageData(0, 0, image.width, image.height);
      };
      const [left, right] = [await pixels(first!), await pixels(second!)];
      let minX = Infinity, minY = Infinity, maxX = -1, maxY = -1, differing = 0;
      const rows = new Uint32Array(right.height), columns = new Uint32Array(right.width);
      for (let y = 0; y < right.height; y += 1) for (let x = 0; x < right.width; x += 1) {
        const index = (y * right.width + x) * 4;
        if (Math.abs(right.data[index]! - left.data[index]!) + Math.abs(right.data[index + 1]! - left.data[index + 1]!) + Math.abs(right.data[index + 2]! - left.data[index + 2]!) < Number(least)) continue;
        if (y < right.height * 0.12 || y > right.height * 0.92 || x < 4 || x > right.width - 5) continue;
        if (dark && right.data[index]! + right.data[index + 1]! + right.data[index + 2]! > 490) continue;
        differing += 1;
        rows[y]! += 1; columns[x]! += 1;
        minX = Math.min(minX, x); maxX = Math.max(maxX, x); minY = Math.min(minY, y); maxY = Math.max(maxY, y);
      }
      if (dark) {
        const wall = (counts: Uint32Array) => [...counts.keys()].filter((at) => counts[at]! >= 60);
        const [across, down] = [wall(rows), wall(columns)];
        [minY, maxY, minX, maxX] = across.length && down.length ? [across[0]!, across.at(-1)!, down[0]!, down.at(-1)!] : [Infinity, -1, Infinity, -1];
      }
      return { share: differing / (right.width * right.height), box: maxX < 0 ? null : { left: minX / right.width, top: minY / right.height, width: (maxX - minX) / right.width, height: (maxY - minY) / right.height } };
    }, [before.toString("base64"), after.toString("base64"), dark ? "1" : "", String(least)]);
  };
  /** 🖼️ `least` is the colour distance that counts as another pixel; thin pale linework (dimensions, detail lines) needs a smaller one than walls. */
  const same = async (before: Buffer, after: Buffer, least = 96) => (await compare(before, after, false, least)).share <= SAME;
  const changes = async (before: Buffer, window: Window, what: string, look: (window: Window) => Promise<Buffer> = picture): Promise<Buffer> => {
    const after = await look(window);
    expect(!(await same(before, after)), `${what}: the ${window} window did not change`);
    return after;
  };
  const restores = async (before: Buffer, window: Window, what: string) => {
    expect(await same(before, await picture(window)), `${what}: the ${window} window does not show what it showed before`);
  };
  /** 🧹️ What an export leaves over the windows, closed as a person closes it: the notice about what the format drops, then the command form. */
  const tidy = async () => {
    await settle(400);
    const close = page.getByText(/^(Close|Schließen)$/u).locator("visible=true").first();
    if (await visible(close)) await close.click({ timeout: 2000 }).catch(() => undefined);
    const open = page.locator('[id$=".exportModel-execute"], [id$=".exportSheets-execute"]').locator("visible=true").first();
    if (await visible(open)) await page.locator('[id="framework.category.command"]').first().click({ timeout: 2000 }).catch(() => undefined);
    for (const window of Object.keys(WINDOWS) as Window[]) if (await visible(frame(window).locator('[data-slot="window-action-pane"]'))) await byId(`framework.window.${camel[window]}.engagement.toggle`).click({ timeout: 2000 }).catch(() => undefined);
  };
  const download = async (name: string, run: () => Promise<void>): Promise<Buffer> => {
    const [file] = await Promise.all([page.waitForEvent("download", { timeout: 150000 }), run()]);
    const path = join(out, name);
    await file.saveAs(path);
    await tidy();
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
        if (element.getClientRects().length === 0 || element.closest("canvas, script, style, .sr-only")) continue;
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
    await page.goto(`${url}/`, { waitUntil: "domcontentloaded", timeout: 120000 });
    await ready();
    await settle(3000);
    const title = page.locator("[data-semio-document-name]").first();
    const shown = async (): Promise<string> => ((await visible(title)) ? title.innerText().catch(() => "") : "");
    const reopened = await shown();
    await click(byId("ui.menuBar.file"));
    await click(page.getByRole("menuitem", { name: /(^|\s)(New|Neu)…/u }).first());
    const template = page.locator('[id="command.os.os.newDocument.arg.template.input"]').first();
    if (await template.waitFor({ state: "visible", timeout: 5000 }).then(() => true, () => false)) {
      await click(template);
      await click(page.locator('[role="option"][data-value="blank"]').first());
      await click(page.locator('[id="command-os.os.newDocument-execute"]').first());
    }
    const demo = page.getByRole("combobox").filter({ hasText: /Demo House|Demo-Haus/u });
    for (let tries = 0; tries < 150 && (["", reopened].includes(await shown()) && (await demo.count()) > 0); tries += 1) await page.waitForTimeout(400);
    await settle(3000);
    if (await demo.count()) throw new Error("File > New left the Demo House open");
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
  /** 🏢️ The plan's own button: the ground floor in an empty model, afterwards one storey above the top one. */
  const addStorey = async () => {
    await show("plan");
    await idle();
    const button = page.locator('[id*="bim.measure.plan.storey"]:visible').first();
    if (!(await visible(button))) await click(byId("framework.window.bimEditPlan.measures.unfold"));
    await click(button);
    await settle(1500);
  };
  /** 🏢️ The storeys of the reference house; a new storey is shown at once, so the plan goes back down to the ground floor. */
  const drawStoreys = async () => {
    for (let index = 0; index < HOUSE.storeys; index += 1) await addStorey();
    await idle();
    await click(await within("plan", 0.9, 0.85));
    for (let index = 1; index < HOUSE.storeys; index += 1) { await press("PageDown"); await settle(1500); }
  };
  /** 🔭️ Zooms the plan out at its left edge, so the whole reference house fits into a narrow plan window. */
  const makeRoom = async () => {
    const area = await surface("plan").boundingBox();
    if (!area) throw new Error("the plan has no visible surface");
    await page.mouse.move(area.x + 40, area.y + area.height * 0.62);
    for (let notch = 0; notch < 4; notch += 1) { await page.mouse.wheel(0, 120); await settle(200); }
    await settle(1200);
  };
  const drawOuterWalls = async () => {
    await idle();
    await makeRoom();
    const before = await surface("plan").screenshot();
    await arm("w");
    for (const line of HOUSE.outer) await enter(line);
    await idle();
    await settle(1500);
    await fitPlan(before, HOUSE.width, HOUSE.depth);
  };
  /** 🧭️ Learns where plan metres lie on the page from the outline of `width` by `depth` metres that was drawn since `before`; (0, 0) is its lower left corner. */
  const fitPlan = async (before: Buffer, width: number, depth: number) => {
    const area = await surface("plan").boundingBox();
    if (!area) throw new Error("the plan has no visible surface");
    await page.mouse.move(area.x + area.width / 2, 10);
    await settle(1200);
    const { box } = await compare(before, await surface("plan").screenshot(), true);
    if (!box) throw new Error("drawing the outer walls changed nothing on the plan");
    toPage = calibrate({ left: area.x + box.left * area.width, top: area.y + box.top * area.height, width: box.width * area.width, height: box.height * area.height }, width, depth);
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
  /** 🏬️ Goes from the empty top storey back down and learns the scale again, because the plan frames every storey anew. */
  const downFromEmpty = async (width: number, depth: number) => {
    await click(await within("plan", 0.96, 0.2));
    await settle(600);
    const empty = await surface("plan").screenshot();
    await press("PageDown");
    await settle(1800);
    await fitPlan(empty, width, depth);
  };
  const house = async () => {
    await boot();
    await drawStoreys();
    await drawOuterWalls();
    await drawInnerWalls();
    await placeOpenings();
    await idle();
  };

  return {
    page, out, language, word, part, visibleAfterRelease, audit, begin, note, expect, get effort() { return effort; }, get notes() { return notes; },
    settle, click, clickWith, doubleClick, rightClick, rightDrag, longPress, hover, drag, press, type, undo, visible, surface, frame, node, byId, tab, show, idle, panel, properties, counts, inferred, pickWith, selectedCount,
    commandRow, command, action, arm, focus, enter, at, within, picture, underPointer, compare, same, changes, restores, download, chooseFile, ready, boot, reload, addStorey, drawStoreys, drawOuterWalls, drawInnerWalls, placeOpenings, fitPlan, makeRoom, downFromEmpty, house,
  };
}
