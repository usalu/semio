import { execFileSync } from "node:child_process";
import { createRequire } from "node:module";
import { join } from "node:path";
import { firstPaperBounds, reveal, root, runSteps, session, uiControl, verdicts } from "../../journey-kit.ts";
import { build, folder, photos } from "../../wave3-fixtures.ts";

/** 🔁️ What a browser-kept document shows, saves and stores around an applied redaction: before it, 2 s, 5 s and 15 s after the
 * confirmation without any reload or Save, after a Save and after a reload. Shown: the page text of the pane and the pixels of page 1.
 * Saved: pypdf facts of the file compared with the original. Stored: IndexedDB and localStorage with every compressed run decompressed;
 * the reading before the redaction is the positive control. */
await build();
type Pane = Awaited<ReturnType<typeof session>>;
const SECRET = "Zebra secret 4711";
const MARKS = [SECRET, "Kept line on page one", "Kept page 2", "Kept page 3"];
const sharp = createRequire(join(root, "package.json"))("sharp") as typeof import("sharp");
const python = (...args: string[]) => execFileSync(process.env.PDF_ACCEPTANCE_PYTHON!, ["-I", join(import.meta.dir, "probe-facts.py"), ...args], { encoding: "utf8" });
const facts = (path: string) => JSON.parse(python("facts", path)) as { pages: number; text: string[]; pictures: string[][]; annotations: string[][] };

let dumps = 0;
async function stored(pane: Pane) {
  const rows: { where: string; base64: string }[] = await pane.page.evaluate(async () => {
    const out: { where: string; base64: string }[] = [];
    const encode = (bytes: Uint8Array) => { let text = ""; for (let index = 0; index < bytes.length; index += 32768) text += String.fromCharCode(...bytes.subarray(index, index + 32768)); return btoa(text); };
    const walk = (value: unknown, where: string) => {
      if (value instanceof ArrayBuffer) out.push({ where, base64: encode(new Uint8Array(value)) });
      else if (ArrayBuffer.isView(value)) out.push({ where, base64: encode(new Uint8Array(value.buffer, value.byteOffset, value.byteLength)) });
      else if (typeof value === "string") out.push({ where, base64: encode(new TextEncoder().encode(value)) });
      else if (value && typeof value === "object") for (const [key, entry] of Object.entries(value)) walk(entry, `${where}.${key}`);
    };
    for (const { name } of await indexedDB.databases()) {
      const database = await new Promise<IDBDatabase>((resolve, reject) => { const request = indexedDB.open(name!); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
      for (const store of Array.from(database.objectStoreNames)) {
        const all = <T>(request: IDBRequest<T>) => new Promise<T>((resolve, reject) => { request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
        const objects = database.transaction(store).objectStore(store);
        const [keys, values] = await Promise.all([all(objects.getAllKeys()), all(objects.getAll())]);
        values.forEach((value, index) => walk(value, `${name}/${store}/${JSON.stringify(keys[index])}`));
      }
      database.close();
    }
    const files = async (directory: any, where: string) => { for await (const [name, handle] of directory.entries()) if (handle.kind === "directory") await files(handle, `${where}/${name}`); else walk(await (await handle.getFile()).arrayBuffer(), `${where}/${name}`); };
    await files(await navigator.storage.getDirectory(), "opfs");
    for (const name of await caches.keys()) for (const request of await (await caches.open(name)).keys()) out.push({ where: `cache/${name}/${request.url}`, base64: "" });
    for (let index = 0; index < localStorage.length; index++) walk(localStorage.getItem(localStorage.key(index)!), `localStorage/${localStorage.key(index)}`);
    return out;
  });
  const file = join(import.meta.dir, "../../🗑️generated", process.env.PDF_JOURNEY_OUT!, `storage-${++dumps}.json`);
  await Bun.write(file, JSON.stringify(rows));
  const { hits } = JSON.parse(execFileSync(process.env.PDF_ACCEPTANCE_PYTHON!, ["-I", join(import.meta.dir, "stored-scan.py"), photos.quadrants, file], { encoding: "utf8" })) as { hits: Record<string, string[]> };
  if (!hits["Kept line on page one"]!.length) throw new Error("SCAN BROKEN: the line that is never removed was not found in storage");
  return { entries: rows.map(row => `${row.where.slice(0, 120)} (${Math.round(row.base64.length * 3 / 4)} B)`), hits };
}

async function pixels(pane: Pane) {
  const paper = await pane.page.locator(".semio-canvas-2d-host canvas").first().evaluate(firstPaperBounds);
  if (!paper) return null;
  const shot = await sharp(await pane.page.screenshot({ scale: "css" })).removeAlpha().raw().toBuffer({ resolveWithObject: true });
  const at = (x: number, y: number) => { const index = (Math.round(paper.top + y * paper.zoom) * shot.info.width + Math.round(paper.left + x * paper.zoom)) * 3; return [shot.data[index]!, shot.data[index + 1]!, shot.data[index + 2]!]; };
  const dark = (x0: number, y0: number, x1: number, y1: number) => { let found = 0, all = 0; for (let y = y0; y <= y1; y += 1) for (let x = x0; x <= x1; x += 1) { all++; if (at(x, y).every(channel => channel < 90)) found++; } return Math.round(100 * found / all); };
  return { markedAreaDarkPercent: dark(66, 178, 244, 206), keptLineDarkPercent: dark(72, 285, 260, 303), picture: [at(130, 400), at(230, 400), at(130, 500), at(230, 500)] };
}

async function sample(pane: Pane, at: string) {
  const shown: Record<string, boolean> = {};
  for (const mark of MARKS) shown[mark] = await pane.shows(mark, 1500);
  const rows = await pane.pageRows(), paint = await pixels(pane), storage = await stored(pane);
  await pane.shot(`probe-${at}`);
  const result = { shownInPaneText: shown, rows, pixels: paint, storedIn: storage.hits, entries: storage.entries.length };
  console.log(`TIMING probe ${at} ${JSON.stringify(result)}`);
  return result;
}

async function saved(pane: Pane, name: string) {
  const result = await pane.save(name, 180_000).then(file => facts(file.path), error => ({ error: String(error).slice(0, 300) }));
  console.log(`TIMING probe ${name} ${JSON.stringify(result)}`);
  return result;
}

const original = join(folder, "probe-redaction.pdf");
python("make", original, photos.quadrants);
const before = facts(original);
console.log(`TIMING probe original ${JSON.stringify(before)}`);

const dump = async (pane: Pane, name: string) => { await stored(pane); console.log(`TIMING probe dump ${name} storage-${dumps}.json`); };
const open = async (browser: Parameters<typeof session>[0], name: string) => {
  const pane = await session(browser, "en-US", name);
  await pane.open(original);
  await pane.page.waitForTimeout(8000);
  await (await uiControl(pane.page, "pdf-view-fit-page")).click();
  await pane.page.waitForTimeout(3000);
  return pane;
};
const confirm = async (pane: Pane, action: string, title: string, submit: string) => {
  await pane.press(action);
  await pane.page.getByRole("dialog", { name: title }).getByRole("button", { name: submit, exact: true }).click();
  await pane.page.waitForTimeout(12_000);
};
const mark = (pane: Pane, x: string) => pane.act("create-annotation", { page: "1", object: "redact", text: "x", x, y: "580", width: "190", height: "40", red: "0", green: "0", blue: "0" });

const darkAt = async (page: Pane["page"]) => (await pixels({ page } as Pane))?.markedAreaDarkPercent;
const later = async (pane: Pane) => {
  const page = await pane.context.newPage();
  await page.goto(process.env.PDF_PANE_URL!);
  await page.waitForTimeout(25_000);
  return page;
};

await runSteps(["text-en", "image-en", "hidden-en"], {
  "text-en": async browser => {
    const pane = await open(browser, "redaction-text-en");
    try {
      await pane.act("create-annotation", { page: "1", object: "note", text: "Typedsecret 88", x: "80", y: "590", width: "20", height: "20" });
      await pane.page.waitForTimeout(5000);
      const second = await later(pane);
      await second.screenshot({ path: join(import.meta.dir, "../../🗑️generated", process.env.PDF_JOURNEY_OUT!, "tab2-before.png") });
      await pane.page.bringToFront();
      await mark(pane, "60");
      await pane.page.waitForTimeout(5000);
      await dump(pane, "text-before");
      await confirm(pane, "apply-redactions", "Apply redactions?", "Apply redactions");
      await saved(pane, "en-text.pdf");
      await pane.page.waitForTimeout(3000);
      await dump(pane, "text-after");
      await second.bringToFront();
      await second.waitForTimeout(8000);
      await second.screenshot({ path: join(import.meta.dir, "../../🗑️generated", process.env.PDF_JOURNEY_OUT!, "tab2-after.png") });
      const shownDark = await darkAt(second);
      const paper = await second.locator(".semio-canvas-2d-host canvas").first().evaluate(firstPaperBounds).catch(() => null);
      if (paper) {
        await second.mouse.click(paper.left + 180 * paper.zoom, paper.top + 450 * paper.zoom);
        await second.waitForTimeout(2000);
        await second.keyboard.press("Delete");
        await second.waitForTimeout(8000);
      }
      await second.screenshot({ path: join(import.meta.dir, "../../🗑️generated", process.env.PDF_JOURNEY_OUT!, "tab2-edited.png") });
      console.log(`TIMING probe tab2 ${JSON.stringify({ markedAreaDarkPercent: shownDark, canvas: paper !== null, text: (await second.evaluate(() => document.body.innerText)).replace(/\s+/gu, " ").slice(0, 300) })}`);
      await dump(pane, "text-after-tab2-edit");
      await second.close();
      await pane.page.bringToFront();
      await pane.page.reload();
      await pane.page.waitForTimeout(25_000);
      await dump(pane, "text-reloaded");
      await saved(pane, "en-text-reloaded.pdf");
    } finally { await pane.context.close(); }
  },
  "image-en": async browser => {
    const pane = await open(browser, "redaction-image-en");
    try {
      await pane.act("create-annotation", { page: "1", object: "redact", text: "x", x: "70", y: "232", width: "220", height: "220", red: "0", green: "0", blue: "0" });
      await pane.page.waitForTimeout(5000);
      await dump(pane, "image-before");
      await confirm(pane, "apply-redactions", "Apply redactions?", "Apply redactions");
      await saved(pane, "en-image.pdf");
      await pane.page.waitForTimeout(3000);
      await dump(pane, "image-after");
    } finally { await pane.context.close(); }
  },
  "hidden-en": async browser => {
    const pane = await open(browser, "redaction-hidden-en");
    try {
      const paper = await pane.page.locator(".semio-canvas-2d-host canvas").first().evaluate(firstPaperBounds);
      await pane.page.mouse.click(paper!.left + 180 * paper!.zoom, paper!.top + 450 * paper!.zoom);
      await pane.page.waitForTimeout(2000);
      await pane.showTab("pdf.object");
      await reveal(pane.page, "pdf.object", '[id$="/pdf-object-delete"], [data-ui-node-key="pdf-object-delete"]');
      await (await uiControl(pane.page, "pdf-object-delete")).click();
      await pane.page.waitForTimeout(5000);
      await dump(pane, "hidden-before");
      await confirm(pane, "remove-hidden-information", "Remove hidden information?", "Remove");
      await saved(pane, "en-hidden.pdf");
      await pane.page.waitForTimeout(3000);
      await dump(pane, "hidden-after");
    } finally { await pane.context.close(); }
  },
});
