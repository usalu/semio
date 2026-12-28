/** 🛬️ Verifies EnergyPlus file drop, target feedback, and browser persistence on a Pages export. */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {energyModel, menu} from "./files.ts";
import {ready, until, type Context} from "./lib.ts";
import {families, host, listed} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const source = await Bun.file(energyModel("io", "export", "idf", "tests", "1ZoneUncontrolled.idf")).text();
const {server, url} = await serveStaticSite(folder!);
const browser = await chromium.launch({headless: true, args});
const failures = {count: 0};
try {
  const session = await browser.newContext({locale: "en-GB", viewport: {width: 1600, height: 1000}});
  const page = await session.newPage();
  const context = siteContext(page, url + "?plugin=energy", work!, "file-drop", failures);
  const window = host(context);
  const zone = families().find(family => family.family === "zones")!;
  const zones = async (target: Context) => (await listed(target, zone)).map(row => row.text);
  const imported = () => until(async () => (await zones(context)).some(text => /ZONE ONE/u.test(text)), 30_000, 250);
  const activeDocumentId = async () => {
    if (!await menu(context, "file", /^Recent Documents/u)) return null;
    const dialog = page.locator('[data-semio-documents][role="dialog"]');
    try {
      return await dialog.locator('[data-document-open][aria-current="true"]').getAttribute("data-document-open", {timeout: 8000}).catch(() => null);
    } finally {
      await page.keyboard.press("Escape");
    }
  };
  const archiveLinks = (): Promise<string[]> => page.evaluate(async () => {
    const reply = await fetch("/semio-documents", {cache: "no-store"});
    if (!reply.ok) return [];
    const document = new DOMParser().parseFromString(await reply.text(), "text/html");
    return [...document.querySelectorAll<HTMLAnchorElement>('a[href^="/semio-documents/raw?"]')].map(link => link.getAttribute("href")!);
  });
  await page.goto(context.url, {waitUntil: "domcontentloaded"});
  if (!context.check("model mounted", await ready(context))) throw new Error("model did not mount");
  if (!await until(async () => !(await page.locator("body").innerText({timeout: 2000})).includes("Opening example Demo"), 30_000, 250)) throw new Error("example did not settle");
  const defaultZones = await zones(context);
  if (!defaultZones.length) throw new Error("the initial example has no zones");
  const defaultModel = (target: Context) => until(async () => JSON.stringify(await zones(target)) === JSON.stringify(defaultZones), 10_000, 250);
  const before = new Set(await archiveLinks());
  const result = await window.evaluate((target: Element, body: string) => {
    const box = target.getBoundingClientRect();
    const dataTransfer = new DataTransfer();
    dataTransfer.items.add(new File([body], "1ZoneUncontrolled.idf", {type: "text/plain"}));
    const init = {bubbles: true, cancelable: true, dataTransfer, clientX: box.left + box.width / 2, clientY: box.top + box.height / 2};
    const over = new DragEvent("dragover", init);
    target.dispatchEvent(over);
    const marked = target.closest("[data-file-drop-target]");
    const outline = marked === null ? null : getComputedStyle(marked);
    const highlighted = outline !== null && outline.outlineStyle !== "none" && outline.outlineStyle !== "hidden" && parseFloat(outline.outlineWidth) >= 1 && outline.outlineColor !== "rgba(0, 0, 0, 0)" && outline.outlineColor !== "transparent";
    target.dispatchEvent(new DragEvent("dragleave", init));
    const clearedOnLeave = marked !== null && target.closest("[data-file-drop-target]") === null;
    target.dispatchEvent(new DragEvent("dragover", init));
    const markedAgain = target.closest("[data-file-drop-target]") !== null;
    const drop = new DragEvent("drop", init);
    target.dispatchEvent(drop);
    return {over: over.defaultPrevented, drop: drop.defaultPrevented, highlighted, clearedOnLeave, clearedOnDrop: markedAgain && target.closest("[data-file-drop-target]") === null};
  }, source);
  context.check("shell handles the drop", result.over && result.drop);
  context.check("target has a visible outline during dragging", result.highlighted);
  context.check("target highlight clears when dragging leaves the page", result.clearedOnLeave);
  context.check("target highlight clears on drop", result.clearedOnDrop);
  if (context.check("the imported EnergyPlus zone appears", await imported())) {
    const archiveId = await activeDocumentId();
    context.check("the import selects a saved document", archiveId);
    const archive = archiveId && await until(async () => (await archiveLinks()).find(link => !before.has(link) && new URL(link, url).searchParams.get("documentId") === archiveId), 8000, 250);
    context.check("the import creates a local archive for the selected document", archive);
    for (let reload = 1; reload <= 2; reload++) {
      await page.reload({waitUntil: "domcontentloaded"});
      if (!context.check(`model remounts after reload ${reload}`, await ready(context))) continue;
      context.check(`the imported archive survives reload ${reload}`, archive && (await archiveLinks()).includes(archive.value!));
      if (context.check(`the imported zone reopens on reload ${reload}`, await imported())) {
        context.check(`the same saved document is selected after reload ${reload}`, archiveId && await activeDocumentId() === archiveId);
      }
    }
    const newTab = await session.newPage();
    try {
      const fresh = siteContext(newTab, context.url, work!, "file-drop-new-tab", failures);
      await newTab.goto(fresh.url, {waitUntil: "domcontentloaded"});
      context.check("a new tab opens the starting model", await ready(fresh) && await defaultModel(fresh));
      context.check("no new-tab browser errors", !fresh.errors.length, JSON.stringify(fresh.errors));
    } finally { await newTab.close(); }
    const example = new URL(context.url);
    example.searchParams.set("example", "demo");
    await page.goto(example.href, {waitUntil: "domcontentloaded"});
    context.check("an explicit Demo request takes precedence over same-tab recall", await ready(context) && await defaultModel(context));
    context.check("the explicitly requested example preserves the local archive", archive && (await archiveLinks()).includes(archive.value!));
  }
  context.check("no browser errors", !context.errors.length, JSON.stringify(context.errors));
} finally {
  await browser.close();
  server.close();
}
process.exitCode = failures.count ? 1 : 0;
