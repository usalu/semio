/** 🧰️ Shared harness of the note browser journeys against the built site: boot, the authoritative document (the ink scene the
 * guest projected, read from the canvas host's React fiber), visible-control gestures, strict fault collection and one report
 * per journey under `🗑️generated/verify/<name>/`. A journey fails on any console error, page error, failed request, HTTP
 * error, request to another host or visible fault notice. */
import { chromium } from "playwright";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { evidenceFile, releaseEvidenceDirectory, releaseUrl } from "./📦️site-evidence.mjs";
import { releaseBrowserRevision } from "./📦️release-browser-revision.mjs";
import { trackBrowserOrigin } from "./📦️browser-matrix-policy.mjs";

export const url = new URL(process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6081/").href;
export const workspace = join(import.meta.dirname, "..", "..", "..", "..", "..", "..", "..");
export const mod = process.platform === "darwin" ? "Meta" : "Control";
export const canvasSelector = '[data-surface-id^="window:"][data-surface-id*="note-composite"]';
const faultElements = "[data-semio-window-fault], [data-semio-os-shell-error], [data-semio-transient-notice][role=alert], [data-fault], [data-staged-refusal]";
const revision = url === releaseUrl ? releaseBrowserRevision() : undefined;
/** 🪪️ Reads the build identity from the site used for the browser checks. */
export async function servedSiteIdentity(baseUrl = url) {
  try {
    const response = await fetch(new URL(evidenceFile, baseUrl), { cache: "no-store" });
    const identity = response.ok ? await response.json() : null;
    if (!identity || !["prototype", "release"].includes(identity.profile) || !/^[a-f0-9]{64}$/u.test(identity.artifact)) return null;
    return { profile: identity.profile, artifact: identity.artifact };
  } catch {
    return null;
  }
}

export async function journey(name, run, options = {}) {
  const graphics = ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist"];
  if (process.platform === "darwin") graphics.push("--use-angle=metal");
  const browser = await chromium.launch({ headless: process.env.SEMIO_PROBE_HEADED !== "1", args: [...graphics, "--enable-precise-memory-info", "--js-flags=--expose-gc"] });
  return runJourney(browser, name, run, options).finally(() => browser.close());
}

export async function runJourney(browser, name, run, options = {}) {
  const identity = await servedSiteIdentity();
  const artifact = identity?.artifact ?? null;
  const out = join(import.meta.dirname, "🗑️generated", identity?.profile === "release" && url === releaseUrl ? releaseEvidenceDirectory : "verify", name);
  mkdirSync(out, { recursive: true });
  const lines = [];
  const faults = [];
  const requests = [];
  const checks = [];
  const allowed = [];
  const t0 = Date.now();
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-US", permissions: ["clipboard-read", "clipboard-write"], acceptDownloads: true, ...options.context });
  const fault = (kind, text) => faults.push(`${Date.now() - t0} ${kind} ${String(text).slice(0, 800)}`);
  trackBrowserOrigin(context, url, fault);
  const watch = (page) => {
    page.on("console", (message) => {
      const line = `${Date.now() - t0} ${message.type()} ${message.text().slice(0, 2000)}`;
      lines.push(line);
      if (message.type() === "error") fault("console", message.text());
    });
    page.on("pageerror", (error) => fault("pageerror", error.stack || error.message || error));
    page.on("crash", () => fault("crash", page.url()));
    page.on("request", (request) => requests.push(request.url()));
    page.on("requestfailed", (request) => request.failure()?.errorText !== "net::ERR_ABORTED" && fault("requestfailed", `${request.url()} ${request.failure()?.errorText}`));
    page.on("response", (response) => response.status() >= 400 && fault("http", `${response.status()} ${response.url()}`));
  };
  context.on("page", watch);
  let page;
  let shots = 0;
  const tools = {
    out,
    artifact,
    context,
    browser,
    lines,
    requests,
    check(label, pass, detail) {
      checks.push({ label, pass: Boolean(pass), detail });
      console.log(`${pass ? "PASS" : "FAIL"} [${name}] ${label}${detail === undefined ? "" : ` ${JSON.stringify(detail)?.slice(0, 600)}`}`);
    },
    /** 🙈️ Declares faults this journey provokes on purpose; anything else still fails it. */
    expect(pattern) {
      allowed.push(pattern);
    },
    async open({ boot = true, at = url } = {}) {
      const next = await context.newPage();
      await next.goto(at, { waitUntil: "domcontentloaded" });
      if (boot) await ready(next);
      page = next;
      return next;
    },
    async shot(target, label) {
      shots += 1;
      await target.screenshot({ path: join(out, `${String(shots).padStart(2, "0")}-${label.replace(/[^a-z0-9]+/gi, "-")}.png`) }).catch(() => {});
    },
    faults: () => faults.filter((line) => !allowed.some((pattern) => pattern.test(line))),
  };
  try {
    if (options.initScript) await context.addInitScript(options.initScript);
    if (options.boot === false) page = await context.newPage();
    else page = await tools.open();
    await run(page, tools);
  } catch (error) {
    tools.check("journey ran to the end", false, String(error?.stack ?? error).slice(0, 1500));
    if (page) await tools.shot(page, "crash");
  }
  for (const open of context.pages()) {
    const notices = await open.locator(faultElements).allInnerTexts().catch(() => []);
    for (const notice of notices) fault("notice", notice || "(no text)");
  }
  if (identity) {
    const current = await servedSiteIdentity();
    if (current?.artifact !== artifact || current.profile !== identity.profile) tools.check("the same build was served throughout the journey", false);
  }
  if (revision !== undefined && revision !== releaseBrowserRevision()) tools.check("the browser harness stayed current throughout the journey", false);
  const remaining = tools.faults();
  if (remaining.length) tools.check("no console, page, request or notice faults", false, remaining.slice(0, 8));
  const report = { name, url, artifact, revision, at: new Date().toISOString(), passed: checks.filter((c) => c.pass).length, failed: checks.filter((c) => !c.pass).length, checks, faults: remaining };
  writeFileSync(join(out, "report.json"), JSON.stringify(report, null, 2));
  writeFileSync(join(out, "console.txt"), [...lines, "--- faults ---", ...faults].join("\n"));
  console.log(`== ${name}: ${report.passed} passed, ${report.failed} failed, ${remaining.length} faults`);
  return report;
}

/** 🚀️ Waits for the booted shell and its canvas; a boot failure or a language question is reported as the error it is. */
export async function ready(page, timeout = 180000) {
  const state = await page.waitForFunction(
    () => (document.querySelector("[data-semio-os-ready]") ? "ready" : document.querySelector("[data-semio-os-shell-error], [data-semio-window-fault]") ? "fault" : document.querySelector('[data-slot="shell-locale-picker"]') ? "picker" : null),
    undefined,
    { timeout },
  );
  const value = await state.jsonValue();
  if (value !== "ready") throw new Error(`boot ended in ${value}: ${(await page.locator("body").innerText()).slice(0, 600)}`);
  await page.locator(canvasSelector).first().waitFor({ timeout });
  await page.locator(`${canvasSelector} [data-ink-world]`).first().waitFor({ state: "attached", timeout: 30000 });
  await page.locator(`${canvasSelector} [data-ink-block-id]`).first().waitFor({ timeout: 8000 }).catch(() => {});
  await settled(page);
}

/** 🌳️ Installs `window.__inkProps(selector)`: the CURRENT props of one canvas host, found by walking React's committed tree
 * from its container. The fiber hanging on a DOM node can be the previous render, one edit behind. */
const INSTALL = () => {
  window.__inkProps = (selector) => {
    const surface = document.querySelector(selector)?.getAttribute("data-surface-id");
    if (surface === undefined || surface === null) return null;
    let container = document.querySelector(selector);
    let key;
    while (container && !(key = Object.keys(container).find((name) => name.startsWith("__reactContainer$")))) container = container.parentElement;
    if (!container) return null;
    const stack = [container[key].stateNode.current];
    while (stack.length) {
      const fiber = stack.pop();
      const node = fiber.memoizedProps?.node;
      if (node?.inkCanvas && node.surfaceId === surface) return fiber.memoizedProps;
      if (fiber.sibling) stack.push(fiber.sibling);
      if (fiber.child) stack.push(fiber.child);
    }
    return null;
  };
};

/** 📄️ The document and scene lanes the guest projected to one ink window. */
export async function scene(page, selector = canvasSelector) {
  await page.evaluate(INSTALL);
  return page.evaluate((selector) => {
    const ink = window.__inkProps(selector)?.node.inkCanvas;
    if (!ink) return null;
    return { document: JSON.parse(ink.documentJson || "null"), selection: JSON.parse(ink.selectionJson || "null"), bytes: ink.documentJson.length };
  }, selector);
}

/** 📨️ Dispatches one app command through the canvas host's action port. Only for set-up that has no visible control. */
export async function act(page, action, args = {}, selector = canvasSelector) {
  await page.evaluate(INSTALL);
  return page.evaluate(({ action, args, selector }) => {
    const { node, onAction } = window.__inkProps(selector);
    onAction({ controllerId: node.controllerId, action, args: { surfaceId: node.surfaceId, ...args } });
  }, { action, args, selector });
}

export const flatten = (blocks = []) => blocks.flatMap((block) => [block, ...flatten(block.children)]);
export const blocks = async (page) => flatten((await scene(page))?.document?.blocks);
export const byId = (all, id) => all.find((block) => block.id === id);
export const fresh = (before, after) => after.filter((block) => !byId(before, block.id));
export const plain = (block) => (block?.paragraphs ?? []).map((paragraph) => paragraph.runs.map((run) => run.text).join("")).join("\n");
export const state = (block) => (typeof block?.state === "string" ? JSON.parse(block.state) : block?.state);

const sorted = (value) => (Array.isArray(value) ? value.map(sorted) : value && typeof value === "object" ? Object.fromEntries(Object.keys(value).sort().map((key) => [key, sorted(value[key])])) : value);

/** 🔏️ The document without the camera, as canonical text: what undo, redo, reload and re-import must reproduce exactly. */
export async function canonical(page) {
  const { camera, ...document } = (await scene(page))?.document ?? {};
  return JSON.stringify(sorted(document));
}

export async function settled(page, quiet = 1500, timeout = 30000) {
  const end = Date.now() + timeout;
  let last = await canonical(page);
  let since = Date.now();
  while (Date.now() < end && Date.now() - since < quiet) {
    await page.waitForTimeout(150);
    const next = await canonical(page);
    if (next !== last) since = Date.now();
    last = next;
  }
  return last;
}

/** ⏳️ Polls the document until the predicate holds, returning the last blocks either way. */
export async function until(page, predicate, timeout = 8000) {
  const end = Date.now() + timeout;
  let value = await blocks(page);
  while (!predicate(value) && Date.now() < end) {
    await page.waitForTimeout(150);
    value = await blocks(page);
  }
  return value;
}

export const canvasBox = (page) => page.locator(canvasSelector).first().boundingBox();
export const blockElement = (page, id) => page.locator(`${canvasSelector} [data-ink-block-id="${id}"]`).first();
export const blockBox = (page, id) => blockElement(page, id).boundingBox();
export const centre = (box) => ({ x: box.x + box.width / 2, y: box.y + box.height / 2 });

export async function drag(page, from, to, { steps = 12, modifiers = [] } = {}) {
  for (const key of modifiers) await page.keyboard.down(key);
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(to.x, to.y, { steps });
  await page.mouse.up();
  for (const key of modifiers) await page.keyboard.up(key);
  await page.waitForTimeout(100);
}

/** 🗺️ A spot of the composite canvas in screen pixels, as fractions of its size. */
export async function spot(page, fx, fy) {
  const box = await canvasBox(page);
  return { x: box.x + box.width * fx, y: box.y + box.height * fy };
}

/** 🧽️ Removes the editable blocks after Select All is visible in the canvas. */
export async function clearNote(page) {
  const sceneBefore = (await scene(page))?.document;
  const ids = (sceneBefore?.blocks ?? []).filter((block) => block.visible && !block.locked).map((block) => block.id);
  if (!ids.length) return;
  await focusCanvas(page);
  await page.keyboard.press(`${mod}+a`);
  await page.waitForFunction(({ selector, ids }) => {
    const selection = JSON.parse(window.__inkProps(selector)?.node.inkCanvas?.selectionJson || "[]");
    const selected = new Set(Array.isArray(selection) ? selection : []);
    return ids.every((id) => selected.has(id));
  }, { selector: canvasSelector, ids }, { timeout: 8000 });
  await page.keyboard.press("Delete");
  const removed = new Set(ids);
  await until(page, (all) => all.every((block) => !removed.has(block.id)));
  await settled(page);
}

export async function focusCanvas(page) {
  await page.locator(`${canvasSelector} [data-ink-world]`).first().evaluate((world) => world.parentElement.focus());
}

export async function deselect(page) {
  await focusCanvas(page);
  await page.keyboard.press("Escape");
}

export async function select(page, id, options = {}) {
  let box = await blockBox(page, id);
  if (box.width < 4) {
    box = await blockElement(page, id).locator("path").first().boundingBox();
    await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2, options);
  } else {
    const corner = { x: box.x + Math.min(box.width / 2, 12), y: box.y + Math.min(box.height / 2, 6) };
    const hit = await blockElement(page, id).evaluate((element, at) => element.contains(document.elementFromPoint(at.x, at.y)), corner);
    const at = hit ? corner : centre(box);
    await page.mouse.click(at.x, at.y, options);
  }
  await page.waitForTimeout(250);
  return box;
}

/** 👆️ Whether a pointer at the centre of the element would really hit it, and what it would hit instead. */
export function reachable(page, selector) {
  return page.locator(selector).first().evaluate((element) => {
    const box = element.getBoundingClientRect();
    const top = document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2);
    return element.contains(top) ? { ok: true } : { ok: false, covering: top?.closest("button,[id]")?.id || top?.outerHTML.slice(0, 160) };
  });
}

/** 📂️ Opens the insert menu for a canvas point: the corner button when it can be hit, else the canvas context menu there, which
 * places at once. Answers whether a placing click must follow. */
export async function openInsert(page, at) {
  const button = `${canvasSelector} [data-ink-insert-button]`;
  if ((await reachable(page, button)).ok) {
    await page.locator(button).click();
    return true;
  }
  await page.mouse.click(at.x, at.y, { button: "right" });
  return false;
}

const TOOL_MENUS = [[/^text-(left|center|right)$/, "textAlign"], [/^kind-/, "paragraphStyle"], [/^color/, "text-color"], [/^highlight/, "text-highlight"], [/^ui\.ink\.color/, "inkColor"], [/^(addRow|addColumn|removeRow|removeColumn|renameColumn)/, "tableActions"], [/^(align|distribute)-/, "align"], [/^(front|forward|backward|back|group|ungroup|lock)$/, "more"]];

/** 🎛️ One selection toolbar entry, opening the toolbar menu that holds it first. */
export async function tool(page, id) {
  const entry = page.locator(`[data-ink-tool="${id}"]`).first();
  const menu = TOOL_MENUS.find(([pattern]) => pattern.test(id))?.[1];
  if (menu && !(await entry.isVisible().catch(() => false))) await page.locator(`[data-ink-tool="${menu}"]`).first().click({ timeout: 8000 });
  return entry;
}

/** ➕️ Inserts one kind through the visible insert menu and places it with the pointer; returns the new block. */
export async function insert(page, id, at) {
  const before = await blocks(page);
  const place = await openInsert(page, at);
  await page.locator(`[data-ink-insert="${id}"]`).click({ timeout: 8000 });
  if (place && id !== "image") await page.mouse.click(at.x, at.y);
  const after = await until(page, (all) => all.length > before.length);
  await settled(page);
  return fresh(before, after)[0];
}

/** 🧰️ Picks a canvas utility through its labelled shell control, in either language, unfolding the utility bar first. */
export async function utility(page, english, german) {
  const name = new RegExp(`^(${english}|${german})( .*)?$`);
  const choice = () => page.getByRole("button", { name }).or(page.getByRole("radio", { name })).or(page.getByRole("tab", { name })).first();
  if (!(await choice().isVisible().catch(() => false))) {
    const unfold = page.locator('[id="framework.window.noteComposite.utilityBar.unfold"]');
    if (await unfold.isVisible()) await unfold.click({ timeout: 5000 });
    const group = /^(Pencil|Stroke Eraser|Point Eraser)$/.test(english) ? "Draw" : /^(Image|Table|Math|Text)$/.test(english) ? "Block" : null;
    if (group && !(await choice().isVisible().catch(() => false))) await page.locator(`[id="ui.utilities.note-composite.group.group:${group}"]`).click({ timeout: 5000 });
  }
  await choice().click({ timeout: 8000 });
  await page.waitForTimeout(300);
}

/** 🔎️ Opens the shell's search (mod+P) and picks the entry whose label matches. */
export async function palette(page, query, label) {
  await page.keyboard.press(`${mod}+p`);
  const input = page.locator('[id$="ui.search.input"], [role="dialog"] input, [cmdk-input]').first();
  await input.waitFor({ timeout: 8000 });
  await input.fill(query);
  await page.getByRole("option", { name: label }).first().click({ timeout: 8000 });
  await page.waitForTimeout(500);
}

/** 📂️ File, Open: the navbar button and its file picker. */
export async function openFile(page, file) {
  const chooser = page.waitForEvent("filechooser", { timeout: 10000 });
  await page.locator('[id="framework.document.open"]').click({ timeout: 8000 });
  await (await chooser).setFiles(file);
}

/** 📦️ Import Document: the search entry for a whole document archive. */
export async function importDocument(page, file) {
  const chooser = page.waitForEvent("filechooser", { timeout: 10000 });
  await palette(page, "Import Document", /^Import Document/);
  await (await chooser).setFiles(file);
}

export const newDocument = (page) => page.locator('[id="framework.document.new"]').click({ timeout: 8000 });

/** 🎚️ Chooses one value of a staged command argument, whichever control the shell drew for it. */
export async function chooseArgument(page, argument, option) {
  const combobox = page.getByRole("combobox", { name: argument });
  if (await combobox.count()) {
    await combobox.first().click();
    await page.getByRole("option", { name: option, exact: true }).click();
    return;
  }
  await page.getByRole("radio", { name: option, exact: true }).or(page.getByRole("button", { name: option, exact: true })).first().click();
}

export async function openInspector(page) {
  const probe = page.locator('[id*="note-inspector"]').first();
  if (await probe.isVisible().catch(() => false)) return;
  await page.getByRole("button", { name: /^(Inspection|Inspektion)$/ }).first().click({ timeout: 8000 });
  await probe.waitFor({ timeout: 8000 });
}

/** 🔢️ Types a value into one inspector row and commits it by leaving the field, as a person does. */
export async function inspect(page, row, value) {
  const input = page.locator(`[id$="note-inspector.${row}.input"]`).first();
  await input.fill(String(value));
  await input.press("Tab");
  await page.waitForTimeout(300);
}

/** 📥️ Delivers clipboard strings or files to the canvas root through the browser's own paste or drop event. */
export function deliver(page, type, { strings = {}, files = [] }, at) {
  return page.locator(`${canvasSelector} [data-ink-world]`).first().evaluate((world, { type, strings, files, at }) => {
    const root = world.parentElement;
    const data = new DataTransfer();
    for (const [mime, value] of Object.entries(strings)) data.setData(mime, value);
    for (const file of files) data.items.add(new File([file.base64 ? Uint8Array.from(atob(file.base64), (c) => c.charCodeAt(0)) : file.text], file.name, { type: file.type }));
    root.focus();
    const event = type === "paste" ? new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true }) : new DragEvent("drop", { dataTransfer: data, clientX: at?.x, clientY: at?.y, bubbles: true, cancelable: true });
    root.dispatchEvent(event);
  }, { type, strings, files, at });
}

/** 🗄️ A digest of every stored document record of the browser backbone, to see when an edit reached the device. */
export function stored(page) {
  return page.evaluate(async () => {
    const database = await new Promise((resolve, reject) => {
      const request = indexedDB.open("semio.backbone");
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    if (!database.objectStoreNames.contains("documents")) return { records: 0, digest: "" };
    const store = database.transaction("documents").objectStore("documents");
    const ask = (request) => new Promise((resolve, reject) => {
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    const [keys, values] = await Promise.all([ask(store.getAllKeys()), ask(store.getAll())]);
    database.close();
    const rows = keys.map((key, index) => [String(key), values[index]]).filter(([key]) => !key.startsWith("blob"));
    const digest = rows.map(([key, value]) => {
      const bytes = value.mirror?.staged?.archive ?? value.archive ?? new Uint8Array();
      let sum = 0;
      for (const byte of bytes) sum = (sum * 31 + byte) >>> 0;
      return `${key}:${bytes.length}:${sum}`;
    }).join("|");
    return { records: rows.filter(([, value]) => value.archive || value.mirror?.staged).length, digest };
  });
}

/** 💾️ Waits until the stored bytes differ from `before` and then hold still. */
export async function persisted(page, before = "", timeout = 30000) {
  const end = Date.now() + timeout;
  let last = await stored(page);
  let since = Date.now();
  while (Date.now() < end) {
    await page.waitForTimeout(250);
    const next = await stored(page);
    if (next.digest !== last.digest) since = Date.now();
    last = next;
    if (last.records && last.digest !== before && Date.now() - since > 1500) return last;
  }
  return last;
}

export const source = (path) => JSON.parse(readFileSync(join(workspace, path), "utf8"));
