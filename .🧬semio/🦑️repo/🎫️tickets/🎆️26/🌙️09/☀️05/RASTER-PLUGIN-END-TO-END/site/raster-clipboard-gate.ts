//! 📋️ Packed Raster keyboard clipboard and history witness with an isolated in-memory port.
import assert from "node:assert/strict";
import type { Page } from "playwright";
import sharp from "sharp";
import { artifactLayer } from "../🔬️raster-check-driver.ts";
import { offerPictureFixtureV1, releasePictureFixturesV1 } from "./raster-pattern-fixture.ts";

type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = { emptyExample(page: Page): Promise<void>; exportPixels(page: Page): Promise<Pixels>; waitForImport(page: Page, existing: string[]): Promise<void> };
const composite = '[data-surface-id$=":raster-composite"]';
const timeout = 180_000;

/** 🧪️ Install before navigation using `context.addInitScript`; no real clipboard method is called. */
export function installRasterMemoryClipboardV1(): void {
  let items: ClipboardItem[] = [], text = "", image: Blob | undefined;
  const trace: Record<string, unknown>[] = [];
  (globalThis as any).__rasterClipboardTrace = trace;
  const record = (event: Record<string, unknown>) => { if (trace.length < 80) trace.push(event); };
  const node = (target: EventTarget | null) => target instanceof Element ? { tag: target.tagName, role: target.getAttribute("role"), id: target.id.slice(0, 120), editable: (target as HTMLElement).isContentEditable } : null;
  (globalThis as any).__rasterClipboardObserve = () => {
    (globalThis as any).__rasterClipboardObserver?.disconnect();
    trace.length = 0;
    let notices = 0;
    const observer = new MutationObserver(changes => {
      for (const change of changes) {
        const target = change.target instanceof Element ? change.target : change.target.parentElement;
        const notice = target?.closest('[data-notice-code],[role="status"],[role="alert"],[data-semio-task-manager-window]');
        if (notice && notices++ < 24) record({ kind: "notice", code: notice.getAttribute("data-notice-code"), role: notice.getAttribute("role"), text: notice.textContent?.trim().slice(0, 180) });
      }
    });
    observer.observe(document.body, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ["data-notice-code", "data-semio-task-manager-cancel"] });
    (globalThis as any).__rasterClipboardObserver = observer;
    setTimeout(() => observer.disconnect(), 45_000);
  };
  window.addEventListener("keydown", event => {
    if (!/^[cxv]$/iu.test(event.key)) return;
    const detail = { kind: "key", key: event.key, code: event.code, trusted: event.isTrusted, ctrl: event.ctrlKey, meta: event.metaKey, shift: event.shiftKey, target: node(event.target), active: node(document.activeElement) };
    record({ ...detail, phase: "capture", prevented: event.defaultPrevented });
    setTimeout(() => record({ ...detail, phase: "after-dispatch", prevented: event.defaultPrevented }), 0);
  }, true);
  for (const capture of [true, false]) document.addEventListener("keydown", event => {
    if (/^[cxv]$/iu.test(event.key)) record({ kind: "key-document", phase: capture ? "capture" : "bubble", key: event.key, trusted: event.isTrusted, prevented: event.defaultPrevented, target: node(event.target) });
  }, capture);
  for (const kind of ["copy", "cut", "paste"] as const) window.addEventListener(kind, event => {
    const detail = { kind, trusted: event.isTrusted, target: node(event.target), active: node(document.activeElement), types: Array.from(event.clipboardData?.types ?? []) };
    record({ ...detail, phase: "capture", prevented: event.defaultPrevented });
    setTimeout(() => record({ ...detail, phase: "after-dispatch", prevented: event.defaultPrevented }), 0);
  }, true);
  (globalThis as any).__rasterMemoryPngWrites = 0;
  Object.defineProperty(navigator, "clipboard", { configurable: true, value: {
    write: async (value: ClipboardItem[]) => {
      const copies: ClipboardItem[] = [];
      record({ kind: "write-start", types: value.map(item => [...item.types]) });
      try {
        let nextText = "", nextImage: Blob | undefined;
        for (const item of value) {
          const data: Record<string, Blob> = {};
          for (const type of item.types) data[type] = await item.getType(type);
          copies.push(new ClipboardItem(data));
          nextText ||= await data["text/plain"]?.text() ?? "";
          nextImage ??= data["image/png"];
        }
        items = copies;
        text = nextText;
        image = nextImage;
        if (items.some(item => item.types.includes("image/png"))) (globalThis as any).__rasterMemoryPngWrites++;
        record({ kind: "write-done", types: items.map(item => [...item.types]) });
      } catch (error) { record({ kind: "write-failed", name: error instanceof Error ? error.name : "unknown" }); throw error; }
    },
    read: async () => { record({ kind: "read", types: items.map(item => [...item.types]) }); return items; },
    writeText: async (value: string) => { record({ kind: "write-text", length: value.length }); text = value; image = undefined; items = [new ClipboardItem({ "text/plain": new Blob([value], { type: "text/plain" }) })]; },
    readText: async () => { record({ kind: "read-text", length: text.length }); return text; },
  } });
  for (const kind of ["copy", "cut"] as const) window.addEventListener(kind, event => { if (event.isTrusted) event.preventDefault(); }, true);
  window.addEventListener("paste", event => {
    if (!event.isTrusted) return;
    event.preventDefault(); event.stopImmediatePropagation();
    const data = new DataTransfer();
    if (text) data.setData("text/plain", text);
    if (image) data.items.add(new File([image], "clipboard.png", { type: "image/png" }));
    (event.target ?? document).dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true, composed: true }));
  }, true);
}

/** 🖼️ Checks advertised Copy, Cut, Paste and history using independent PNG pixels. */
export async function verifyRasterClipboardV1(page: Page, gate: Gate, mode: "release" | "diagnostic" = "diagnostic"): Promise<void> {
  const diagnostics = mode === "diagnostic" ? process.env : {};
  assert.equal(await page.evaluate(() => typeof (globalThis as any).__rasterMemoryPngWrites), "number", "Install the isolated clipboard before navigation");
  await gate.emptyExample(page);
  const surface = page.locator(composite).first();
  const keys = async (): Promise<string[]> => (JSON.parse(await surface.getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[]).flatMap(layer => layer.imageKey ? [layer.imageKey] : []);
  const width = 32, height = 32, raw = Buffer.alloc(width * height * 4);
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    const at = (y * width + x) * 4; raw[at] = (x * 7 + y * 3) & 255; raw[at + 1] = (x ^ y) & 255; raw[at + 2] = (x * 11 + y * 17) & 255; raw[at + 3] = 255;
  }
  const encoded = await sharp(raw, { raw: { width, height, channels: 4 } }).png().toBuffer();
  const decoded = await sharp(encoded).ensureAlpha().raw().toBuffer();
  assert.deepEqual(decoded, raw, "Independent PNG decode must preserve the fixture");
  const prior = await keys();
  assert.match(await offerPictureFixtureV1(page, "clipboard-fixture.png", "image/png", encoded), /^fed clipboard-fixture[.]png /u);
  await gate.waitForImport(page, prior); await releasePictureFixturesV1(page);
  const imported = await artifactLayer(page, "Imported Image");
  await imported.row.press("Enter");
  await imported.row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout });
  await imported.panel.click();
  const editor = surface.getByRole("application", { name: "Image editor", exact: true });
  const before = await gate.exportPixels(page);
  assert.deepEqual([before.info.width, before.info.height, before.info.channels], [512, 512, 4]);
  const expected = Buffer.alloc(before.data.length);
  for (let y = 0; y < height; y++) raw.copy(expected, ((240 + y) * 512 + 240) * 4, y * width * 4, (y + 1) * width * 4);
  assert.deepEqual(before.data, expected, "Imported fixture must be exactly centred");
  const crop = Buffer.alloc(7 * 5 * 4), cut = Buffer.from(expected);
  for (let y = 0; y < 5; y++) {
    raw.copy(crop, y * 7 * 4, ((16 + y) * width + 16) * 4, ((16 + y) * width + 23) * 4);
    cut.fill(0, ((256 + y) * 512 + 256) * 4, ((256 + y) * 512 + 263) * 4);
  }
  await editor.focus(); await page.keyboard.press("m");
  await surface.and(page.locator('[data-scene-utility="selectMarquee"]:not([data-tool-transition])')).waitFor({ timeout });
  for (let i = 0; i < 6; i++) await page.keyboard.press("Shift+ArrowRight");
  for (let i = 0; i < 4; i++) await page.keyboard.press("Shift+ArrowDown");
  await page.keyboard.press("Enter");
  if (mode === "release") await editor.and(page.locator('[data-pixel-selection="ready"]')).waitFor({ timeout });
  else await page.getByRole("status").filter({ hasText: /^Edit (applied|submitted)$/u }).first().waitFor({ timeout });
  const clipboardWait = Number(diagnostics.RASTER_CLIPBOARD_WAIT_MS ?? 30_000);
  assert.ok(Number.isSafeInteger(clipboardWait) && clipboardWait > 0 && clipboardWait <= timeout);
  const waitWrite = async (count: number) => {
    try { await (await page.waitForFunction(count => (globalThis as any).__rasterMemoryPngWrites >= count, count, { timeout: clipboardWait })).dispose(); }
    catch (error) {
      const state = await page.evaluate(selector => {
        const active = document.activeElement as HTMLElement | null, selection = window.getSelection(), surface = document.querySelector(selector);
        return {
          platform: navigator.platform, clipboardTypes: typeof navigator.clipboard, clipboardItem: typeof ClipboardItem,
          active: active ? { tag: active.tagName, role: active.getAttribute("role"), id: active.id.slice(0, 120), editable: active.isContentEditable, outer: active.outerHTML.slice(0, 400), ancestors: (() => { const result = []; let node: HTMLElement | null = active; for (let i = 0; node && i < 12; i++, node = node.parentElement) result.push({ tag: node.tagName, role: node.getAttribute("role"), editable: node.getAttribute("contenteditable"), slot: node.getAttribute("data-slot"), window: node.getAttribute("data-window-instance-id"), shell: node.getAttribute("data-shell-id") }); return result; })() } : null,
          selection: selection ? { type: selection.type, collapsed: selection.isCollapsed, rangeCount: selection.rangeCount } : null,
          utility: surface?.getAttribute("data-scene-utility"), transition: surface?.getAttribute("data-tool-transition"),
          layers: (() => { try { return (JSON.parse(surface?.getAttribute("data-layers-json") ?? "[]") as { name?: string; width?: number; height?: number }[]).map(layer => ({ name: layer.name, width: layer.width, height: layer.height })).slice(0, 8); } catch { return []; } })(),
          selected: [...document.querySelectorAll('[role="treeitem"][aria-selected="true"]')].map(node => node.textContent?.trim().slice(0, 100)).slice(0, 4),
          notices: [...document.querySelectorAll('[data-notice-code],[role="status"],[role="alert"]')].map(node => ({ code: node.getAttribute("data-notice-code"), text: node.textContent?.trim().slice(0, 180) })).filter(row => row.code || row.text).slice(-12),
          trace: (globalThis as any).__rasterClipboardTrace,
        };
      }, composite).catch(() => undefined);
      console.error("[PACKED CLIPBOARD DIAGNOSTIC]", JSON.stringify({ expectedWrites: count, state }));
      throw error;
    }
  };
  const checkPng = async () => {
    const bytes = await page.evaluate(async () => {
      const item = (await navigator.clipboard.read()).find(item => item.types.includes("image/png"));
      return item ? Array.from(new Uint8Array(await (await item.getType("image/png")).arrayBuffer())) : null;
    });
    assert.ok(bytes, "Clipboard must expose an in-memory PNG");
    const output = await sharp(Buffer.from(bytes)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    assert.deepEqual([output.info.width, output.info.height, output.info.channels], [7, 5, 4]);
    assert.deepEqual(output.data, crop, "Clipboard PNG must match the independent crop");
  };
  if (diagnostics.RASTER_CLIPBOARD_MENU_ONLY === "1") {
    if (diagnostics.RASTER_CLIPBOARD_RESELECT === "1") { const selected = await artifactLayer(page, "Imported Image"); await selected.row.press("Enter"); await selected.row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout: 10_000 }); console.log("[PACKED MENU COPY] imported layer reselected"); }
    await page.evaluate(() => (globalThis as any).__rasterClipboardObserve());
    const edit = page.getByRole("menubar").getByRole("menuitem", { name: "Edit", exact: true });
    await edit.click({ timeout: 10_000 });
    const copy = page.getByRole("menu").getByRole("menuitem", { name: /^Copy(?:\s|$)/u }).first();
    await copy.waitFor({ timeout: 10_000 });
    console.log("[PACKED MENU COPY]", JSON.stringify(await copy.evaluate(element => ({ text: element.textContent?.trim().slice(0, 120), disabled: element.getAttribute("aria-disabled") }))));
    assert.notEqual(await copy.getAttribute("aria-disabled"), "true");
    const stopSamples = diagnostics.RASTER_CLIPBOARD_SAMPLE === "1" ? await (await import("./raster-worker-sample.ts")).beginWorkerSamplesV1(page) : undefined;
    await copy.click({ timeout: 10_000 });
    if (stopSamples) { await new Promise(resolve => setTimeout(resolve, 2000)); await stopSamples(); }
    if (diagnostics.RASTER_CLIPBOARD_STACK === "1") { await new Promise(resolve => setTimeout(resolve, 2000)); await (await import("./raster-worker-stack.ts")).inspectWorkerStacksV1(page); }
    await waitWrite(1); await checkPng();
    console.log("[PACKED MENU COPY] exact PNG published");
    return;
  }
  await editor.focus();
  assert.equal(await editor.evaluate(element => element === document.activeElement), true, "The editor must own focus for the Copy shortcut");
  await page.evaluate(() => (globalThis as any).__rasterClipboardObserve());
  await page.keyboard.press("ControlOrMeta+c");
  try { await waitWrite(1); }
  catch (error) {
    if (diagnostics.RASTER_CLIPBOARD_AB === "1") {
      const report: Record<string, unknown> = {};
      try {
        await page.evaluate(() => (globalThis as any).__rasterClipboardObserve());
        const edit = page.getByRole("menubar").getByRole("menuitem", { name: "Edit", exact: true });
        await edit.click({ timeout: 10_000 });
        const copy = page.getByRole("menu").getByRole("menuitem", { name: /^Copy(?:\s|$)/u }).first();
        await copy.waitFor({ timeout: 10_000 });
        report.item = await copy.evaluate(element => ({ text: element.textContent?.trim().slice(0, 120), disabled: element.getAttribute("aria-disabled"), shortcut: element.getAttribute("aria-keyshortcuts"), title: element.getAttribute("title") }));
        if (await copy.getAttribute("aria-disabled") !== "true") {
          await copy.click({ timeout: 10_000 });
          await (await page.waitForFunction(() => (globalThis as any).__rasterMemoryPngWrites > 0, undefined, { timeout: 15_000 })).dispose();
          await checkPng(); report.png = "exact";
        }
      } catch (failure) { report.error = failure instanceof Error ? failure.message.slice(0, 300) : "unknown"; }
      report.trace = await page.evaluate(() => (globalThis as any).__rasterClipboardTrace).catch(() => undefined);
      console.error("[PACKED CLIPBOARD MENU AB]", JSON.stringify(report));
    }
    throw error;
  }
  await checkPng();
  assert.deepEqual((await gate.exportPixels(page)).data, expected, "Copy leaves pixels unchanged");
  const beforeCut = await keys();
  await editor.focus(); await page.keyboard.press("ControlOrMeta+x"); await waitWrite(2); await checkPng(); await gate.waitForImport(page, beforeCut);
  assert.deepEqual((await gate.exportPixels(page)).data, cut, "Cut clears exactly the selected pixels");
  const cutKeys = await keys();
  await editor.focus(); await page.keyboard.press("ControlOrMeta+z"); await gate.waitForImport(page, cutKeys);
  assert.deepEqual((await gate.exportPixels(page)).data, expected, "Undo restores Cut");
  await editor.focus(); await page.keyboard.press("ControlOrMeta+Shift+z"); await gate.waitForImport(page, beforeCut);
  assert.deepEqual((await gate.exportPixels(page)).data, cut, "Redo restores Cut");
  const pasteBase = await keys();
  await editor.focus();
  await page.evaluate(() => (globalThis as any).__rasterClipboardObserve());
  await page.keyboard.press("ControlOrMeta+v");
  const pasted = async (present: boolean) => {
    const witness = await page.waitForFunction(({ selector, present, pasteBase }) => {
      const layers = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as { imageKey?: string; name?: string }[];
      const images = layers.filter(layer => layer.imageKey);
      if (images.length !== pasteBase.length + Number(present) || !pasteBase.every(key => images.some(layer => layer.imageKey === key))) return false;
      return !present || images.some(layer => !pasteBase.includes(layer.imageKey!) && layer.name === "Imported Image");
    }, { selector: composite, present, pasteBase }, { timeout });
    await witness.dispose();
  };
  try { await pasted(true); }
  catch (error) {
    const state = await page.evaluate(selector => ({
      trace: (globalThis as any).__rasterClipboardTrace,
      layers: (JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as { name?: string; imageKey?: string }[])
        .map(layer => ({ name: layer.name, imageKey: layer.imageKey })),
    }), composite).catch(() => undefined);
    console.error("[PACKED CLIPBOARD PASTE]", JSON.stringify(state));
    throw error;
  }
  assert.deepEqual((await gate.exportPixels(page)).data, expected, "Paste restores exactly the cut pixels");
  await editor.focus(); await page.keyboard.press("ControlOrMeta+z"); await pasted(false); assert.deepEqual((await gate.exportPixels(page)).data, cut, "Undo removes Paste");
  await editor.focus(); await page.keyboard.press("ControlOrMeta+Shift+z"); await pasted(true); assert.deepEqual((await gate.exportPixels(page)).data, expected, "Redo restores Paste");
  console.log("Passed isolated keyboard Copy/Cut/Paste, PNG bytes and pixel-exact history.");
}
