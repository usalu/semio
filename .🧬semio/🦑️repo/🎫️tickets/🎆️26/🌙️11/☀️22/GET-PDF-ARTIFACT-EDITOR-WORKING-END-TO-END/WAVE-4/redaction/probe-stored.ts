import { execFileSync } from "node:child_process";
import { join } from "node:path";
import { runSteps, session } from "../../journey-kit.ts";
import { build, folder, photos } from "../../wave3-fixtures.ts";

/** 🗄️ Every browser store searched for removed content after a redaction or "Remove hidden information" that follows a page reload.
 * Each reading lists, per marker, the stored values that hold it in any compressed layer; the reading before the removal is the positive
 * control, the unremoved line found afterwards the second one. */
await build();
type Pane = Awaited<ReturnType<typeof session>>;
const SECRET = "Zebra secret 4711";
const TYPED = "Typedsecret 88";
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
    for (const name of await caches.keys()) for (const request of await (await caches.open(name)).keys()) { const body = await (await (await caches.open(name)).match(request))!.arrayBuffer(); if (body.byteLength < 2_000_000) walk(body, `cache/${name}/${request.url}`); }
    for (let index = 0; index < localStorage.length; index++) walk(localStorage.getItem(localStorage.key(index)!), `localStorage/${localStorage.key(index)}`);
    for (let index = 0; index < sessionStorage.length; index++) walk(sessionStorage.getItem(sessionStorage.key(index)!), `sessionStorage/${sessionStorage.key(index)}`);
    return out;
  });
  const file = join(import.meta.dir, "../../🗑️generated", process.env.PDF_JOURNEY_OUT!, `storage-${++dumps}.json`);
  await Bun.write(file, JSON.stringify(rows));
  const { hits, skipped } = JSON.parse(execFileSync(process.env.PDF_ACCEPTANCE_PYTHON!, ["-I", join(import.meta.dir, "stored-scan.py"), photos.quadrants, file], { encoding: "utf8" })) as { hits: Record<string, string[]>; skipped: string[] };
  if (skipped.length > 0) console.log(`TIMING probe unsearched ${JSON.stringify(skipped)}`);
  if (!hits["Kept line on page one"]!.length) throw new Error("SCAN BROKEN: the line that is never removed was not found in storage");
  return { entries: rows.map(row => `${row.where.slice(0, 120)} (${Math.round(row.base64.length * 3 / 4)} B)`), hits };
}

type Pane2 = Pane;
const original = join(folder, "probe-redaction.pdf");
python("make", original, photos.quadrants);

const dump = async (pane: Pane2, name: string) => {
  const { hits } = await stored(pane);
  if (name === "before" && !hits[SECRET]!.length && !hits[TYPED]!.length) throw new Error("SCAN BROKEN: no secret was found before the removal");
  const keys = await pane.page.evaluate(async () => {
    const database = await new Promise<IDBDatabase>((resolve) => { const request = indexedDB.open("semio.backbone"); request.onsuccess = () => resolve(request.result); });
    const keys = await new Promise<IDBValidKey[]>((resolve) => { const request = database.transaction("documents").objectStore("documents").getAllKeys(); request.onsuccess = () => resolve(request.result); });
    database.close();
    return keys.map(key => String(key).replace("\u0000", " "));
  });
  console.log(`TIMING probe ${name} ${JSON.stringify({ keys, hits, notices: (await pane.notices()).slice(-4) })}`);
};
const open = async (browser: Parameters<typeof session>[0], name: string) => {
  const pane = await session(browser, "en-US", name);
  await pane.open(original);
  await pane.page.waitForTimeout(8000);
  return pane;
};
const reload = async (pane: Pane2) => {
  await pane.page.waitForTimeout(6000);
  await pane.page.reload();
  const shown = await pane.shows("Kept line on page one", 90_000);
  await pane.page.waitForTimeout(8000);
  console.log(`TIMING probe reload keptLineShown ${shown}`);
};
const confirm = async (pane: Pane2, action: string, title: string, submit: string) => {
  await pane.press(action);
  await pane.page.getByRole("dialog", { name: title }).getByRole("button", { name: submit, exact: true }).click();
  await pane.page.waitForTimeout(14_000);
};
const note = async (pane: Pane2) => {
  await pane.act("create-annotation", { page: "1", object: "note", text: TYPED, x: "80", y: "590", width: "20", height: "20" });
  await pane.page.waitForTimeout(5000);
};
const redaction = async (pane: Pane2, x: string, y: string, width: string, height: string) => {
  await pane.act("create-annotation", { page: "1", object: "redact", text: "x", x, y, width, height, red: "0", green: "0", blue: "0" });
  await pane.page.waitForTimeout(3000);
};
const redact = async (pane: Pane2) => {
  await redaction(pane, "60", "580", "190", "40");
  await redaction(pane, "70", "232", "220", "220");
  await dump(pane, "before");
  await confirm(pane, "apply-redactions", "Apply redactions?", "Apply redactions");
};
const hide = (pane: Pane2) => confirm(pane, "remove-hidden-information", "Remove hidden information?", "Remove");
const after = async (pane: Pane2, name: string) => {
  await dump(pane, "after-removal");
  const file = await pane.save(`${name}.pdf`, 180_000).then(saved => facts(saved.path), error => ({ error: String(error).slice(0, 300) }));
  console.log(`TIMING probe saved ${JSON.stringify(file)}`);
  await pane.page.waitForTimeout(3000);
  await dump(pane, "after-save");
  await reload(pane);
  await dump(pane, "after-reload");
};
const scenario = (name: string, run: (pane: Pane2) => Promise<void>) => async (browser: Parameters<typeof session>[0]) => {
  const pane = await open(browser, name);
  try { await run(pane); await after(pane, name); } finally { await pane.context.close(); }
};

const tabFacts = async (pane: Pane2, at: string) => {
  await pane.page.bringToFront();
  await pane.page.waitForTimeout(3000);
  const shows = { secret: await pane.shows(SECRET, 8000), kept: await pane.shows("Kept line on page one", 3000) };
  await pane.shot(`tab2-${at}`);
  const text = (await pane.page.evaluate(() => document.body.innerText)).replace(/\s+/gu, " ").slice(0, 400);
  const layer = (await pane.pageText().catch(() => "unreadable")).replace(/\s+/gu, " ").slice(0, 200);
  console.log(`TIMING probe tab2 ${at} ${JSON.stringify({ shows, layer, notices: (await pane.notices()).slice(-5), faults: pane.faults.slice(-5), text })}`);
};
const saveFacts = async (pane: Pane2, name: string) => {
  const file = await pane.save(`${name}.pdf`, 60_000).then(saved => facts(saved.path), error => ({ error: String(error).slice(0, 300) }));
  console.log(`TIMING probe saved ${name} ${JSON.stringify({ file, notices: (await pane.notices()).slice(-4) })}`);
};

await runSteps(["redact-reload", "hidden-reload", "twice"], {
  "tabs": async browser => {
    const first = await open(browser, "stored-tab1");
    try {
      await note(first);
      await first.page.waitForTimeout(5000);
      const second = await session(browser, "en-US", "stored-tab2", undefined, { context: first.context });
      second.page.on("console", message => { if (/409|folder|diverg|replaced|removal|removed/iu.test(message.text())) console.log(`TIMING probe tab2console ${message.type()} ${message.text().replace(/\s+/gu, " ").slice(0, 300)}`); });
      await second.page.waitForTimeout(20_000);
      await tabFacts(second, "opened");
      await first.page.bringToFront();
      await redaction(first, "60", "580", "190", "40");
      await redaction(first, "70", "232", "220", "220");
      await dump(first, "before");
      await tabFacts(second, "marked");
      await first.page.bringToFront();
      await confirm(first, "apply-redactions", "Apply redactions?", "Apply redactions");
      await first.page.waitForTimeout(10_000);
      await dump(first, "after-removal");
      await tabFacts(second, "after-removal");
      await saveFacts(second, "tab2-after-removal");
      await dump(first, "after-tab2-save");
      await second.act("create-annotation", { page: "1", object: "note", text: "Secondtab 55", x: "200", y: "590", width: "20", height: "20" }).catch(error => console.log(`TIMING probe tab2 edit failed ${String(error).slice(0, 200)}`));
      await second.page.waitForTimeout(8000);
      await tabFacts(second, "edited");
      await dump(first, "after-tab2-edit");
      await second.page.reload();
      await second.page.waitForTimeout(30_000);
      await tabFacts(second, "reloaded");
      await saveFacts(second, "tab2-reloaded");
      await dump(first, "after-tab2-reload");
      await first.page.bringToFront();
      await first.page.reload();
      await first.page.waitForTimeout(30_000);
      await saveFacts(first, "tab1-reloaded");
      await dump(first, "after-tab1-reload");
    } finally { await first.context.close(); }
  },
  "told": async browser => {
    const pane = await open(browser, "stored-told");
    try {
      await note(pane);
      await reload(pane);
      await pane.page.evaluate(async () => {
        const database = await new Promise<IDBDatabase>((resolve) => { const request = indexedDB.open("semio.backbone"); request.onsuccess = () => resolve(request.result); });
        const keys = await new Promise<IDBValidKey[]>((resolve) => { const request = database.transaction("documents").objectStore("documents").getAllKeys(); request.onsuccess = () => resolve(request.result); });
        database.close();
        const id = keys.map(key => String(key).split("\u0000")).find(([path]) => path!.includes("local-documents"))![1]!;
        localStorage.setItem("semio.removal.pending", JSON.stringify({ [id]: "0".repeat(64) }));
      });
      for (const start of [1, 2]) {
        await pane.page.reload();
        await pane.page.waitForTimeout(25_000);
        console.log(`TIMING probe start ${start} ${JSON.stringify({ notices: await pane.notices() })}`);
      }
    } finally { await pane.context.close(); }
  },
  "redact-reload": scenario("stored-redact-reload", async pane => {
    await note(pane);
    await reload(pane);
    await redact(pane);
  }),
  "hidden-reload": scenario("stored-hidden-reload", async pane => {
    await note(pane);
    await pane.press("undo", true);
    await pane.page.waitForTimeout(3000);
    await reload(pane);
    await dump(pane, "before");
    await hide(pane);
  }),
  "twice": scenario("stored-twice", async pane => {
    await hide(pane);
    await note(pane);
    await reload(pane);
    await redact(pane);
  }),
});
