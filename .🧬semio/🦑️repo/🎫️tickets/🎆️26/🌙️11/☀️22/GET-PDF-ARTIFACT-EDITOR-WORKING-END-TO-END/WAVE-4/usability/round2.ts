/** 📱️ Usability round 2 against a served site, one browser after another: phone header, stored-document line, panel, reading, ink, tablet tabs, cut labels, drop at
 * every size, keyboard-only use, forced colours and reduced motion. Usage: `PDF_PANE_URL=… sh run-one.sh usability-round2 WAVE-4/usability/round2 [step …]` */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { chromium, type Browser, type Page } from "playwright";

const here = import.meta.dir, root = resolve(here, "../../../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const url = process.env.PDF_PANE_URL!, out = join(here, "../../🗑️generated/usability/round2");
mkdirSync(out, { recursive: true });
const fixtures = join(here, "../../🗑️generated/fixtures"), report = readFileSync(join(fixtures, "report.pdf"));
const verdict = (step: string, pass: boolean, evidence: unknown = "") => console.log(pass ? "PASS" : "FAIL", step, JSON.stringify(evidence).slice(0, 900));
const only = process.argv.slice(2);

const sizes = { phone: [390, 844], tablet: [820, 1180], small: [1100, 800], desktop: [1440, 900] } as const;
async function boot(browser: Browser, size: keyof typeof sizes, locale: "en-US" | "de-DE" = "en-US", extra: Parameters<Browser["newContext"]>[0] = {}) {
  const [width, height] = sizes[size], touch = size === "phone" || size === "tablet";
  const context = await browser.newContext({ locale, viewport: { width, height }, hasTouch: touch, isMobile: touch, deviceScaleFactor: size === "phone" ? 3 : 1, acceptDownloads: true, ...extra });
  const page = await context.newPage(), faults: string[] = [];
  page.on("pageerror", error => faults.push(String(error).slice(0, 200)));
  await page.goto(url);
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady !== undefined, null, { timeout: 240_000 });
  await page.keyboard.press("Escape");
  await page.waitForTimeout(4000);
  return { context, page, faults };
}
const shot = (page: Page, name: string) => page.screenshot({ path: join(out, `${name}.png`) });
async function drop(page: Page, x: number, y: number) {
  const data = await page.evaluateHandle(bytes => { const transfer = new DataTransfer(); transfer.items.add(new File([new Uint8Array(bytes)], "quarterly-figures-2026-final.pdf", { type: "application/pdf" })); return transfer; }, [...report]);
  for (const type of ["dragover", "drop"]) await page.evaluate(([type, data, x, y]) => (document.elementFromPoint(x as number, y as number) ?? document.body).dispatchEvent(new DragEvent(type as string, { bubbles: true, cancelable: true, dataTransfer: data as DataTransfer, clientX: x as number, clientY: y as number })), [type, data, x, y] as const);
  await page.waitForTimeout(8000);
}
const canvas = async (page: Page) => (await page.locator(".semio-canvas-2d-host canvas").filter({ visible: true }).first().boundingBox())!;
const pixels = (page: Page) => page.locator(".semio-canvas-2d-host canvas").filter({ visible: true }).first().screenshot();

const steps: Record<string, (browser: Browser) => Promise<void>> = {
  async phone(browser) {
    const { context, page, faults } = await boot(browser, "phone"), touch = await context.newCDPSession(page);
    await drop(page, 195, 450);
    await shot(page, "phone-1-opened");
    const header = await page.evaluate(() => {
      const name = document.querySelector("[data-semio-document-name]")?.getBoundingClientRect(), logo = document.querySelector('[data-slot="app-name"]')?.previousElementSibling?.getBoundingClientRect();
      return { name: name && [name.left, name.right], logo: logo && [logo.left, logo.right], label: document.querySelector("[data-semio-document-name]")?.getAttribute("aria-label") };
    });
    verdict("phone: opened by drop and the name does not overlap the logo", !!header.name && !!header.logo && header.name[0]! >= header.logo[1]!, header);
    await page.locator("[data-semio-document-name]").tap();
    await shot(page, "phone-2-full-name");
    await page.locator("[data-semio-document-name]").tap();
    const fold = await page.locator("[data-semio-folded-documents]").boundingBox().catch(() => null);
    verdict("phone: the stored documents take one line", !!fold && fold.height <= 48, fold);
    await page.locator("[data-semio-folded-documents] summary").tap();
    await shot(page, "phone-3-documents-open");
    await page.locator("[data-semio-folded-documents] summary").tap();
    const box = await canvas(page);
    const before = await pixels(page);
    await touch.send("Input.synthesizeScrollGesture", { x: box.x + box.width / 2, y: box.y + box.height * 0.8, yDistance: -box.height * 0.9, speed: 800, gestureSourceType: "touch" });
    await page.waitForTimeout(3000);
    await shot(page, "phone-4-swiped");
    verdict("phone: a swipe scrolls the document", !before.equals(await pixels(page)));
    await touch.send("Input.synthesizePinchGesture", { x: box.x + box.width / 2, y: box.y + box.height * 0.3, scaleFactor: 2.5, gestureSourceType: "touch" });
    await page.waitForTimeout(3000);
    await shot(page, "phone-5-zoomed");
    const zoomed = await pixels(page);
    for (let tap = 0; tap < 2; tap += 1) {
      await touch.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x: box.x + box.width / 2, y: box.y + box.height / 2 }] });
      await page.waitForTimeout(30);
      await touch.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
      await page.waitForTimeout(80);
    }
    await page.waitForTimeout(3000);
    await shot(page, "phone-6-double-tap");
    verdict("phone: a double tap changes the zoom", !zoomed.equals(await pixels(page)));
    await shot(page, "phone-6b-after");
    await page.locator('[id="ui.mobilePanel.toggle"]').tap();
    await page.waitForTimeout(1500);
    await shot(page, "phone-7-panel");
    const panel = await page.evaluate(() => document.querySelector('[data-slot="mobile-panel-content"]')?.textContent?.length ?? 0);
    verdict("phone: Panel shows content at once", panel > 0, panel);
    await page.locator('[id="ui.mobilePanel.toggle"]').tap();
    await page.getByRole("tab", { name: "Navigate and find", exact: true }).first().tap();
    await page.getByRole("button", { name: "Draw freehand" }).or(page.getByText("Draw freehand", { exact: true })).first().tap();
    await page.getByRole("tab", { name: "Page", exact: true }).first().tap();
    await page.waitForTimeout(1500);
    const paper = await canvas(page), at = (t: number) => ({ x: paper.x + paper.width * (0.15 + 0.7 * t), y: paper.y + paper.height * (0.45 + 0.12 * Math.sin(t * Math.PI * 4)) });
    await touch.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [at(0)] });
    for (let sample = 1, started = Date.now(); sample <= 90; sample += 1) {
      await touch.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [at(sample / 90)] });
      await page.waitForTimeout(Math.max(0, started + sample * 16.7 - Date.now()));
    }
    await shot(page, "phone-8-drawing");
    await touch.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    await page.waitForTimeout(5000);
    await shot(page, "phone-9-drawn");
    verdict("phone: no page errors", faults.length === 0, faults);
    await context.close();
  },
  async tablet(browser) {
    const { context, page } = await boot(browser, "tablet", "de-DE");
    await drop(page, 300, 600);
    await shot(page, "tablet-1-opened");
    const cut = await page.evaluate(() => [...document.querySelectorAll('[data-slot="mode-dock-tab"] [data-slot="inline-label"]')].filter(label => label.scrollWidth > label.clientWidth + 1).map(label => label.textContent));
    verdict("tablet: opened by drop and every window tab name is whole", cut.length === 0 && (await page.title()).startsWith("quarterly"), { cut, title: await page.title() });
    await context.close();
  },
  async labels(browser) {
    const { context, page } = await boot(browser, "small");
    await drop(page, 500, 500);
    const label = page.locator('[data-slot="tree-label"]').filter({ hasText: "Add bookmark" }).first();
    await label.hover();
    await page.waitForTimeout(500);
    await shot(page, "small-1-hover");
    const whole = await label.evaluate(element => ({ cut: element.scrollWidth > element.clientWidth + 1, title: element.getAttribute("title"), text: element.textContent }));
    verdict("1100 px: a hovered property label is whole", !whole.cut, whole);
    const box = await canvas(page), before = await pixels(page);
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await page.mouse.wheel(0, box.height);
    await page.waitForTimeout(3000);
    await shot(page, "small-2-scrolled");
    verdict("1100 px: the wheel scrolls to the following pages", !before.equals(await pixels(page)));
    await context.close();
  },
  async keyboard(browser) {
    const { context, page } = await boot(browser, "desktop");
    const focus = () => page.evaluate(() => { const element = document.activeElement as HTMLElement | null, style = element && getComputedStyle(element); return { id: element?.id, name: (element?.getAttribute("aria-label") || element?.textContent || "").trim().slice(0, 40), ring: style ? `${style.outlineStyle} ${style.outlineWidth} ${style.boxShadow.slice(0, 60)}` : "" }; });
    const tabTo = async (test: (at: Awaited<ReturnType<typeof focus>>) => boolean, limit = 250) => { for (let press = 1; press <= limit; press += 1) { await page.keyboard.press("Tab"); const at = await focus(); if (test(at)) return { press, ...at }; } return null; };
    const open = await tabTo(at => at.id === "framework.document.open");
    await shot(page, "keyboard-1-open-focused");
    verdict("keyboard: Tab reaches Open with a visible focus", !!open, open);
    let picked = null;
    for (let attempt = 1; attempt <= 3 && !picked; attempt += 1) {
      const chooser = page.waitForEvent("filechooser", { timeout: 8000 }).catch(() => null);
      await page.keyboard.press("Enter");
      picked = await chooser;
      verdict(`keyboard: Enter on Open asks for a file (press ${attempt})`, !!picked, picked ? "" : { at: await focus(), said: await page.evaluate(() => [...document.querySelectorAll('[role="status"], [role="alert"]')].map(node => node.textContent?.trim()).filter(Boolean).slice(0, 5)) });
    }
    await picked?.setFiles(join(fixtures, "report.pdf"));
    await page.waitForTimeout(9000);
    const title = await tabTo(at => at.name === "Title", 400);
    if (title) { await page.keyboard.press("F2"); await page.waitForTimeout(500); verdict("keyboard: F2 on the row goes into its field", (await page.evaluate(() => document.activeElement?.tagName)) === "INPUT", await focus()); await shot(page, "keyboard-2a-in-field"); await page.keyboard.press("ControlOrMeta+a"); await page.keyboard.type("Typed by keyboard"); await page.keyboard.press("Enter"); await page.waitForTimeout(4000); }
    await shot(page, "keyboard-2-edited");
    verdict("keyboard: the title field is reachable", !!title, title);
    verdict("keyboard: typing changed the document", (await page.evaluate(() => JSON.parse(document.querySelector("[data-history-json]")?.getAttribute("data-history-json") ?? "{}").entries)) > 0, await page.evaluate(() => document.querySelector("[data-history-json]")?.getAttribute("data-history-json")?.slice(0, 300)));
    const download = page.waitForEvent("download", { timeout: 30_000 }).catch(() => null);
    await page.keyboard.press("ControlOrMeta+s");
    const file = await download, bytes = file ? readFileSync((await file.path())!) : null;
    if (bytes) writeFileSync(join(out, "keyboard-saved.pdf"), bytes);
    verdict("keyboard: mod+S saves a file", !!bytes, file?.suggestedFilename() ?? null);
    await context.close();
  },
  async contrast(browser) {
    const { context, page } = await boot(browser, "desktop", "de-DE", { forcedColors: "active", reducedMotion: "reduce" });
    await shot(page, "contrast-1-start");
    await drop(page, 600, 500);
    await page.locator('[id="framework.document.open"]').focus();
    await shot(page, "contrast-2-opened");
    const moving = await page.evaluate(() => document.getAnimations().filter(animation => animation.playState === "running").map(animation => (animation as CSSAnimation).animationName ?? "transition").slice(0, 10));
    verdict("forced colours and reduced motion: opens by drop, nothing keeps moving", (await page.title()).startsWith("quarterly") && moving.length === 0, { moving, title: await page.title() });
    await context.close();
  },
};

const results: string[] = [];
for (const [name, step] of Object.entries(steps)) {
  if (only.length && !only.includes(name)) continue;
  const browser = await chromium.launch();
  try { await step(browser); } catch (error) { verdict(`${name}: ran to the end`, false, String(error).split("\n").slice(0, 3).join(" ")); } finally { await browser.close().catch(() => {}); }
}
writeFileSync(join(out, "done.txt"), results.join("\n"));
