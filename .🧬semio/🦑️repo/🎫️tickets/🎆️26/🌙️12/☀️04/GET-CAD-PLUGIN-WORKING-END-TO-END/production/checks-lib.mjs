/** 🧰️ What the browser checks share: one installed headless Chrome, a fresh store per case, the drawn document, what was said, and whether the editor still answers. */
import { chromium } from "playwright";
import { anchorDrawing } from "./drawn-points.mjs";

export const sleep = ms => new Promise(done => setTimeout(done, ms));
export const shape = "#cad-play-shape .semio-world-3d-host";
export const text = JSON.stringify;
let browser;
export const close = async () => browser?.isConnected() && browser.close();

/** 📂️ Creates a local CAD document and waits for the documented identity and scene transition. */
export async function createFreshCadDocument(page, { requireEmpty = false } = {}) {
  const documents = page.locator("[data-semio-browser-documents]:visible").first();
  const dialog = page.locator('[data-semio-documents][role="dialog"]');
  const list = documents.locator('[data-semio-browser-document-action="list"]');
  const active = '[data-semio-documents] [data-document-open][aria-current="true"], [data-semio-browser-documents] [data-semio-browser-document][aria-current="true"]';
  const openList = async () => {
    if (!await dialog.isVisible() && await list.getAttribute("aria-expanded") !== "true") await list.click();
  };
  const closeDialog = async () => {
    if (!await dialog.isVisible()) return;
    await dialog.getByRole("button", { name: "Close", exact: true }).click();
    await dialog.waitFor({ state: "hidden" });
  };
  await openList();
  const before = await page.waitForFunction(selector => {
    const row = document.querySelector(selector);
    return row?.getAttribute("data-document-open") ?? row?.getAttribute("data-semio-browser-document");
  }, active, { timeout: 15000 });
  const previous = await before.jsonValue();
  await before.dispose();
  await closeDialog();
  await documents.locator('[data-semio-browser-document-action="new"]').click();
  await openList();
  try {
    const ready = await page.waitForFunction(({ active, previous, requireEmpty, shape }) => {
      const row = document.querySelector(active);
      const current = row?.getAttribute("data-document-open") ?? row?.getAttribute("data-semio-browser-document");
      const scene = document.querySelector(shape)?.getAttribute("data-instances-json");
      return Boolean(current && current !== previous && scene !== null && scene !== undefined &&
        (!requireEmpty || JSON.parse(scene).length === 0));
    }, { active, previous, requireEmpty, shape }, { timeout: 30000 });
    await ready.dispose();
  } finally {
    await closeDialog();
  }
}

/** A new context in the one browser, or with `kept` a new page in that context: the site's files stay cached and only the stored documents
 * are removed, which makes a case several times faster. A browser that died with the last case is started again. */
export async function session(url, kept, contextOptions = {}) {
  if (!browser?.isConnected()) browser = await chromium.launch({
    channel: process.env.CAD_BROWSER_CHANNEL ?? (process.platform === "darwin" ? "chrome" : undefined),
    headless: true,
    args: [...(process.platform === "darwin" ? ["--use-angle=metal"] : []), "--enable-gpu", "--ignore-gpu-blocklist"],
  });
  const context = kept ?? await browser.newContext({ viewport: { width: 1400, height: 900 }, acceptDownloads: true, permissions: ["clipboard-read", "clipboard-write"], ...contextOptions });
  if (!kept) await context.addInitScript(() => {
    window.__toasts = [];
    new MutationObserver(() => {
      for (const node of document.querySelectorAll("[role=alert],[role=status]")) {
        const said = (node.textContent ?? "").replace(/…+/g, "").replace(/Close$/, "").trim();
        if (said && !/^(local only|Saved in this browser\.|Undo|Redo)$/.test(said) && !window.__toasts.includes(said)) window.__toasts.push(said.slice(0, 200));
      }
    }).observe(document, { subtree: true, childList: true, characterData: true });
  });
  const page = anchorDrawing(await context.newPage());
  if (kept) {
    await page.goto(new URL("favicon.svg", url).href);
    await page.evaluate(async () => { for (const db of await indexedDB.databases()) indexedDB.deleteDatabase(db.name); localStorage.clear(); sessionStorage.clear(); });
  }
  const logs = [];
  page.on("console", m => { if ((m.type() === "warning" || m.type() === "error") && !/^\s+at |^IO /.test(m.text())) logs.push(m.text().slice(0, 300)); });
  page.on("pageerror", e => logs.push("pageerror " + e.message));
  page.on("crash", () => logs.push("page crashed"));
  const s = { url, context, page, logs };
  s.load = async () => {
    let rejectFault;
    const fault = new Promise((_, reject) => { rejectFault = reject; });
    page.once("pageerror", rejectFault);
    try {
      await Promise.race([page.waitForSelector(`${shape}[data-instances-json]`, { timeout: 200000 }), fault]);
    } finally { page.off("pageerror", rejectFault); }
    await sleep(kept ? 2000 : 5000);
  };
  s.open = async () => { await page.goto(url); await s.load(); };
  /* the first click after a reload fits the camera: spend it on empty ground before looking for anything */
  s.reload = async () => { await sleep(3000); await page.reload(); await s.load(); await page.mouse.click(20, 250); await sleep(1500); };
  s.close = async () => (kept ? page : context).close().catch(() => {});
  /** Every object as the window draws it: placement, name, colour and the content hash of its geometry. */
  s.snap = (of = shape, { allowUnmounted = false } = {}) => page.evaluate(({ selector, allowUnmounted }) => {
    const host = document.querySelector(selector);
    if (allowUnmounted && host?.dataset.instancesJson === undefined) return null;
    const meshes = new Map(JSON.parse(host.dataset.meshesJson ?? "[]").map(m => [m.id, m.content ?? null]));
    const round = v => Math.round(v * 1000) / 1000;
    return JSON.parse(host.dataset.instancesJson ?? "[]").map(i => ({ id: i.id, position: i.position.map(round), rotation: i.rotation.map(round), scale: i.scale.map(round), label: i.label, color: i.color, disabled: i.disabled, geometry: meshes.get(i.meshId) ?? null })).sort((a, b) => a.id.localeCompare(b.id));
  }, { selector: of, allowUnmounted });
  s.count = async () => (await s.snap()).length;
  s.selected = ({ allowUnmounted = false } = {}) => page.evaluate(({ selector, allowUnmounted }) => {
    const host = document.querySelector(selector);
    if (allowUnmounted && host?.dataset.selectionJson === undefined) return null;
    return JSON.parse(host.dataset.selectionJson ?? "{}").selectedIds ?? [];
  }, { selector: shape, allowUnmounted });
  s.until = async (ok, ms = 8000, of) => { const start = Date.now(); for (;;) { const state = await s.snap(of); if (ok(state)) return state; if (Date.now() - start > ms) return null; await sleep(100); } };
  s.said = () => page.evaluate(() => window.__toasts.splice(0).join(" | ").slice(0, 300)).catch(() => "");
  /** Why the editor no longer answers, or null. */
  s.stopped = async () => {
    const trap = logs.find(line => /guest-panic|actor-trapped|page crashed|memory access out of bounds/.test(line));
    if (trap) return (/plugin\.[a-z-]+: [^(]{0,300}(\([^)]{0,200}\))?/.exec(logs.join(" \n "))?.[0] ?? trap).slice(0, 420);
    if (page.isClosed()) return "the page closed";
    return await Promise.race([page.evaluate(sel => document.body.innerText.includes("The editor stopped") ? "The editor stopped" : /has not answered/.test(document.body.innerText) ? "a command has not answered" : document.querySelector(sel) ? null : "the Shape window is gone", shape).catch(e => e.message.slice(0, 120)), sleep(10000).then(() => "the page does not answer")]);
  };
  s.click = async (x, y, options) => { await page.mouse.click(x, y, options); await sleep(500); };
  s.settle = async () => { for (let k = 0; k < 3; k++) { await page.keyboard.press("Escape"); await sleep(150); } };
  s.interaction = async (label, windowId = "cad-play-shape") => {
    const pane = page.locator(`[id=${JSON.stringify(windowId)}]:visible [data-slot="window-engagement-overlay"]:visible`);
    const actions = pane.locator('[data-slot="window-action-pane"]');
    const toggle = pane.locator('[data-slot="window-pane-chrome-toggle"]').first();
    if (!await actions.isVisible()) await toggle.click();
    const normalized = label.toLowerCase();
    const entries = actions.locator('[title]:visible');
    await entries.first().waitFor({ state: "visible", timeout: 10000 });
    const titles = await entries.evaluateAll(nodes => nodes.map(node => node.title));
    const matches = [...new Set(titles.filter(title => title.toLowerCase() === normalized))];
    const options = matches.length > 0 ? matches : [...new Set(titles.filter(title => title.toLowerCase().split(/[^a-z0-9]+/u).includes(normalized)))];
    if (options.length !== 1) throw Error("No unique CAD interaction " + label + " in Actions: " + JSON.stringify(options));
    await actions.getByTitle(options[0], { exact: true }).first().click();
  };
  s.search = async words => { await page.locator("#cad-play-shape").getByText("Search", { exact: true }).click(); await sleep(600); await page.keyboard.type(words, { delay: 90 }); await sleep(900); await page.keyboard.press("Enter"); await sleep(1200); };
  s.box = async (x, y) => { await page.keyboard.press("Shift+B"); await sleep(500); for (const [a, b] of [[x, y], [x + 55, y + 22], [x + 55, y - 40]]) await s.click(a, b); await sleep(800); };
  s.newDocument = async () => {
    const action = page.locator(`[data-semio-browser-document-action="new"]:visible`).first();
    await action.waitFor();
    await createFreshCadDocument(page, { requireEmpty: process.env.CAD_REQUIRE_EMPTY_NEW === "1" });
    await s.load();
  };
  s.step = () => page.evaluate(() => document.querySelector("#cad-play-shape [data-slot='window-tool-step-text']")?.innerText ?? "-");
  s.inspect = async () => { for (let k = 0; k < 3 && !await page.locator("input[id*=inspector]").count(); k++) { await page.locator("[data-slot=panel-tab-button]").filter({ hasText: "Inspection" }).click(); await sleep(1000); } };
  return s;
}

/** Runs one named case on its own store; a stopped editor is reported as CRASH and the next case goes on. */
export async function check(url, name, body, kept) {
  const list = value => value?.replaceAll("imports, then STEP, then", "imports; then STEP; then").split(",").map(n => n.replaceAll("; then", ", then"));
  const only = list(process.env.ONLY), skip = list(process.env.SKIP) ?? [];
  if ((only && !only.includes(name)) || skip.includes(name)) return;
  let result, s;
  try {
    s = await session(url, typeof kept === "function" ? await kept() : kept);
    result = await body(s);
    const stopped = await s.stopped();
    if (stopped) result = `CRASH: ${stopped} (the case said: ${result})`;
  } catch (error) {
    const stopped = await s?.stopped().catch(() => null);
    result = stopped ? `CRASH: ${stopped}` : `NOT POSSIBLE: ${error.message.split("\n")[0].slice(0, 160)}; ${[...new Set(s?.logs ?? [])].slice(-2).join(" ; ")}`;
  }
  if (process.env.SHOT && !String(result).startsWith("ok")) await s?.page.screenshot({ path: `${process.env.SHOT}-${name.replace(/\W+/g, "-")}.png` }).catch(() => {});
  await s?.close();
  console.log(`${name}: ${result}`);
}
