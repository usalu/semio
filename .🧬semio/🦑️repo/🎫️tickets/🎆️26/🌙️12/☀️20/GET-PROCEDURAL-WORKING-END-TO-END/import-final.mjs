/** 📦️ Import on a fresh profile, re-import of stored documents with record hashes before and after, reload, and what follows a stopped Flow host (restart request, seconds until the graph is back): `import-final.mjs <out folder> <foreign archive>`; serve on 127.0.0.1:6199. */
import { mkdirSync, writeFileSync } from "node:fs";
import { base, open, settle, swapGate } from "./matrix-browser.mjs";
import { state } from "./preview-shape.mjs";
const [out, foreign] = process.argv.slice(2);
mkdirSync(out, { recursive: true });
const { context, page, errors } = await open();
const started = Date.now(), seconds = () => Math.round((Date.now() - started) / 100) / 10;
const host = [], restarts = [], report = {};
page.on("console", (message) => { const text = message.text(); if (/Flow host stopped|Flow host is closed|Flow bridge closed|restart|recover/i.test(text)) host.push({ at: seconds(), text: text.slice(0, 500) }); });
context.on("response", (response) => { if (/restart=/.test(response.url())) restarts.push({ at: seconds(), url: decodeURIComponent(response.url()).split("/").pop(), status: response.status(), worker: response.fromServiceWorker() }); });
const stored = () => page.evaluate(async () => {
  const done = (request) => new Promise((resolve, reject) => { request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
  const text = (value) => JSON.stringify(value, (_, v) => (typeof v === "bigint" ? `${v}n` : v instanceof ArrayBuffer ? [...new Uint8Array(v)] : ArrayBuffer.isView(v) ? [...new Uint8Array(v.buffer, v.byteOffset, v.byteLength)] : v));
  const records = {};
  for (const store of ["heads", "archives"]) {
    const database = await done(indexedDB.open("semio-browser-documents"));
    const source = database.transaction(store).objectStore(store);
    const [keys, values] = await Promise.all([done(source.getAllKeys()), done(source.getAll())]);
    for (const [index, key] of keys.entries()) {
      const hash = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text(values[index])));
      records[`${store} ${String(key).replace("\n", " | ").replace(/local-documents\/([0-9a-f]{8})[0-9a-f]+/, "local-documents/$1")}`] = [...new Uint8Array(hash).slice(0, 8)].map((b) => b.toString(16).padStart(2, "0")).join("");
    }
    database.close();
  }
  const last = Object.entries(localStorage).find(([k]) => k.includes("lastDocument"));
  return { records, last: last ? last[1].slice(0, 200) : null, controlled: !!navigator.serviceWorker.controller };
});
const look = async () => {
  const text = await page.evaluate(() => document.body.innerText);
  return { ...(await state(page)), graphGone: /graph cannot be shown|Cannot read properties/.test(text), notices: [...new Set(text.match(/[^\n]*(already stored|Nothing was changed|as a new document|could not|cannot be shown|Imported|Opened)[^\n]{0,120}/g) ?? [])].slice(0, 4) };
};
const watch = async (name, limit) => {
  const from = seconds(), before = host.length;
  let seen, back = null;
  await page.waitForTimeout(3000);
  while (seconds() - from < limit) {
    seen = await look();
    if (seen.drawn && !seen.pill && !seen.graphGone) { back = seconds(); break; }
    await page.waitForTimeout(1500);
  }
  await page.screenshot({ path: `${out}/${name}.png` });
  report[name] = { ...seen, settledAfter: back === null ? null : Math.round((back - from) * 10) / 10, hostLines: host.slice(before).length };
  console.log(name, JSON.stringify(report[name]));
};
const menu = async (top, item) => {
  await page.getByText(top, { exact: true }).first().click();
  await page.waitForTimeout(800);
  await page.locator('[role^="menuitem"]', { hasText: item }).first().click({ timeout: 8000 });
  await page.waitForTimeout(1500);
};
const importFile = async (path) => {
  swapGate();
  const chooser = page.waitForEvent("filechooser", { timeout: 20000 });
  await menu("File", "Import Document");
  await (await chooser).setFiles(path);
};
try {
  await page.goto(`${base}#/generation2d`, { timeout: 60000 });
  await settle(page, 45000);
  report.fresh = await stored();
  await importFile(foreign);
  await watch("imported", 60);
  report.afterImport = await stored();
  await page.reload();
  await page.getByRole("combobox").first().waitFor({ timeout: 60000 });
  await watch("imported-reloaded", 60);
  report.afterReload = await stored();
  const download = page.waitForEvent("download", { timeout: 30000 });
  await menu("File", "Export Document");
  const file = await download, own = `${out}/own-${file.suggestedFilename()}`;
  await file.saveAs(own);
  await page.waitForTimeout(6000);
  report.beforeOwn = await stored();
  await importFile(own);
  await watch("own-reimport", 60);
  report.afterOwn = await stored();
  await importFile(foreign);
  await watch("foreign-reimport", 60);
  report.afterForeign = await stored();
  await page.getByText(/All editors/).first().click();
  await page.waitForTimeout(1500);
  await page.getByText("Open Procedural 3D").click();
  await page.waitForTimeout(20000);
  await page.getByText(/All editors/).first().click();
  await page.waitForTimeout(1500);
  await page.getByText("Open Procedural 2D").click();
  await page.getByRole("combobox").first().waitFor({ timeout: 60000 });
  await watch("switched", 60);
  report.afterSwitch = await stored();
} catch (error) {
  report.failure = String(error).slice(0, 400);
  console.log("failure", report.failure);
  await page.screenshot({ path: `${out}/failure.png` }).catch(() => undefined);
}
Object.assign(report, { host, restarts, errors: [...new Set(errors.map((e) => e.slice(0, 200)))].slice(0, 10) });
writeFileSync(`${out}/report.json`, JSON.stringify(report, null, 1));
await context.close();
