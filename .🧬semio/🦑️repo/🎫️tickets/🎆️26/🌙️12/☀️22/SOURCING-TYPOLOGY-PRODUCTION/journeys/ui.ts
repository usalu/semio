import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { basename } from "node:path";
import { assert, attachFolder, awaitBeacon, dismissIntroduction, join, root, session, url, type Browser, type Locator } from "../../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { byId, type Language } from "./demo-stock.ts";
import { readable } from "./report.ts";
import { cell, column } from "./table.ts";

/** 🕹️ How the new journeys drive the editor: pool selection, the details window by node key, the preview picture, file attachment and drop, undo and folder-backed reload. */

export type Editor = Awaited<ReturnType<typeof open>>;

export async function open(browser: Browser, language: Language) {
  const s = await session(browser, language);
  const { page, t, pool, preview, settle, eventually } = s;
  await page.setViewportSize({ width: 1800, height: 3600 });
  const ready = async () => {
    assert.match((await awaitBeacon(page, Date.now() + 300_000)) ?? "", /^ready/u);
    await dismissIntroduction(page);
    await settle(3000);
  };
  const started = Date.now();
  await page.goto(url, { waitUntil: "commit", timeout: 60_000 });
  await page.locator("tbody tr[data-row-id]").first().waitFor({ state: "visible", timeout: 300_000 });
  const firstContentMs = Date.now() - started;
  await ready();
  const readyMs = Date.now() - started;
  const step = readable(s.step, language);
  const details = () => page.getByRole("tabpanel", { name: "Details", exact: true });
  const node = (key: string) => page.locator(`[id$="/${key}"], [data-ui-node-key="${key}"]`).first();
  const control = async (key: string) => {
    const base = node(key);
    const inner = base.locator("input, textarea, [role=combobox]");
    return (await inner.count()) > 0 ? inner.first() : base;
  };
  const row = (id: string) => pool().locator(`tbody tr[data-row-id="${id}"]`);
  const select = async (id: string) => {
    await row(id).locator("td").nth(1).click();
    await eventually(async () => assert.ok((await details().innerText()).includes(byId(id)[language]), `details do not show ${id}`), 30_000);
  };
  const names = (scope: Locator) => column(scope, t.name);
  const dimensions = async (id: string) => {
    let shown = "";
    await eventually(async () => assert.notEqual(shown = await cell(row(id), t.dimensions), "…", `the dimensions of ${id} stay unknown`), 60_000);
    return shown;
  };
  const choose = async (key: string, option: string | number) => {
    await (await control(key)).click();
    const options = page.getByRole("option");
    await (typeof option === "number" ? options.nth(option) : page.getByRole("option", { name: option, exact: true })).click();
    await settle(600);
  };
  const sections = async () => {
    await (await control("sourcing-details-section")).click();
    const titles = (await page.getByRole("option").allInnerTexts()).map(text => text.trim());
    await page.keyboard.press("Escape");
    return titles;
  };
  const section = (title: string) => choose("sourcing-details-section", title);
  const reveal = async (key: string) => {
    if (await node(key).count() > 0) return;
    for (const title of await sections()) {
      await section(title);
      if (await node(key).count() > 0) return;
    }
    assert.fail(`no section of the details shows ${key}`);
  };
  const type = async (key: string, value: string) => {
    await reveal(key);
    const input = await control(key);
    await input.fill(value);
    await input.press(await input.evaluate(element => element instanceof HTMLTextAreaElement) ? "Tab" : "Enter");
    await settle(1500);
  };
  const value = async (key: string) => { await reveal(key); return (await control(key)).inputValue(); };
  const readout = async (key: string) => (await node(`${key}-slider`).locator('xpath=ancestor::*[.//*[@data-slot="slider-value"]][1]').locator('[data-slot="slider-value"]').first().innerText()).trim();
  const press = async (key: string) => { await node(key).click(); await settle(1200); };
  const history = async (keys: "ControlOrMeta+z" | "ControlOrMeta+Shift+z") => {
    await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    await page.keyboard.press(keys);
    await settle(1500);
  };
  const picture = async () => {
    const canvas = preview().locator("canvas").first();
    let previous = "";
    for (let turn = 0; turn < 40; turn++) {
      const bytes = await canvas.screenshot({ timeout: 10_000 }).catch(() => undefined);
      if (bytes === undefined) { await settle(750); continue; }
      const hash = createHash("md5").update(bytes).digest("hex");
      if (hash === previous) return { hash, bytes: bytes.length };
      previous = hash;
      await settle(750);
    }
    throw new Error("the preview picture never settled");
  };
  /** 🧊️ Where the preview draws something dark, the way an attached model shows against the light grid: how many such pixels and their box. The grid and the gizmo are lighter, the overlaid chrome bands are skipped; a camera that moved by a pixel after a reload leaves it unchanged. */
  const footprint = async () => {
    const bytes = await preview().locator("canvas").first().screenshot({ timeout: 10_000 });
    return page.evaluate(async base64 => {
      const bitmap = await createImageBitmap(new Blob([Uint8Array.from(atob(base64), c => c.charCodeAt(0))]));
      const context = new OffscreenCanvas(bitmap.width, bitmap.height).getContext("2d")!;
      context.drawImage(bitmap, 0, 0);
      const { data, width, height } = context.getImageData(0, 0, bitmap.width, bitmap.height);
      const box = { count: 0, left: width, right: -1, top: height, bottom: -1 };
      for (let y = 60; y < height - 40; y++) for (let x = 0; x < width; x++) {
        const at = (y * width + x) * 4;
        if ((data[at]! + data[at + 1]! + data[at + 2]!) / 3 >= 45) continue;
        box.count++; box.left = Math.min(box.left, x); box.right = Math.max(box.right, x); box.top = Math.min(box.top, y); box.bottom = Math.max(box.bottom, y);
      }
      return box;
    }, bytes.toString("base64"));
  };
  const attach = async (path: string) => {
    await reveal("sourcing-attach-file");
    const chooser = page.waitForEvent("filechooser", { timeout: 20_000 });
    await node("sourcing-attach-file").click();
    await (await chooser).setFiles(path);
    await settle(3000);
  };
  const drop = async (paths: string[]) => {
    const files = paths.map(path => ({ name: basename(path), base64: readFileSync(path).toString("base64") }));
    const transfer = await page.evaluateHandle(entries => {
      const data = new DataTransfer();
      for (const { name, base64 } of entries) data.items.add(new File([Uint8Array.from(atob(base64), c => c.charCodeAt(0))], name, { type: name.endsWith(".png") ? "image/png" : name.endsWith(".jpg") ? "image/jpeg" : "" }));
      return data;
    }, files);
    await node("sourcing-details-name").dispatchEvent("dragover", { dataTransfer: transfer });
    await node("sourcing-details-name").dispatchEvent("drop", { dataTransfer: transfer });
    await settle(3000);
  };
  let folder: string | undefined;
  const persist = async () => {
    folder = (await page.locator("#s-sync-status").count()) === 0 ? "" : join(root, ".cache/b/p/m/sourcing-data", `typology-${language}-${Date.now()}`);
    if (folder) await attachFolder(s, folder);
  };
  const reload = async () => {
    assert.ok(folder !== undefined, "persist() first");
    await settle(3000);
    await page.reload();
    await ready();
    if (folder) await page.locator("#s-folder-reconnect").click();
    await settle(3000);
  };
  const images = () => details().locator('[role="treeitem"]');
  const pickImage = async (name: string) => {
    await section(language === "en" ? "Photos" : "Fotos");
    await images().filter({ hasText: name }).first().click();
    await eventually(async () => assert.equal(await node("sourcing-image-caption").count(), 1, `photo ${name} has no editor`), 15_000);
  };
  const text = (locator: Locator = details()) => locator.innerText();
  return { ...s, names, step, t, firstContentMs, readyMs, ready, details, node, control, row, select, dimensions, choose, sections, section, reveal, type, value, readout, press, history, picture, footprint, attach, drop, persist, reload, images, pickImage, text };
}

/** 🧮️ How many rows a pool or curated table holds, rendered or not: the grid's row count without its header rows. */
export const tableRows = (scope: Locator) => scope.locator("table[aria-rowcount]").first().evaluate(table => Number(table.getAttribute("aria-rowcount")) - table.querySelectorAll("thead tr").length);

/** 🧹️ Ends one editor session with its screenshot. */
export async function close(editor: Editor) {
  await editor.shot("final").catch(() => undefined);
  await editor.context.close();
}
