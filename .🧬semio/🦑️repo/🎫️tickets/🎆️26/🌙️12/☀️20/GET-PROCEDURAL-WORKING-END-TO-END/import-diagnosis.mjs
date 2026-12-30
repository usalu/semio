/** 📥️ Exports a 2D document, imports it again and records the first original Flow error, the stored and active document ids before and after a reload, and whether Export Drawing gives a file when settled and after a slider move: `import-diagnosis.mjs <out folder>`; serve a flow-cause.py copy on 127.0.0.1:6199. */
import { mkdirSync, writeFileSync } from "node:fs";
import { base, look, open, settle } from "./matrix-browser.mjs";
const out = process.argv[2];
mkdirSync(out, { recursive: true });
const { context, page, errors } = await open();
const report = {};

const stored = () => page.evaluate(async () => {
  const short = (value) => JSON.stringify(value, (_, v) => (typeof v === "bigint" ? `${v}n` : ArrayBuffer.isView(v) || v instanceof ArrayBuffer ? `<${v.byteLength}B>` : v))?.slice(0, 300);
  const done = (request) => new Promise((resolve, reject) => { request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
  const out = { url: location.href, local: Object.fromEntries(Object.entries(localStorage).map(([k, v]) => [k, v.slice(0, 300)])), session: Object.fromEntries(Object.entries(sessionStorage).map(([k, v]) => [k, v.slice(0, 300)])), databases: {} };
  for (const { name } of await indexedDB.databases()) {
    const database = await done(indexedDB.open(name));
    for (const store of database.objectStoreNames) {
      const source = database.transaction(store).objectStore(store);
      const [keys, values] = await Promise.all([done(source.getAllKeys(null, 40)), done(source.getAll(null, 40))]);
      out.databases[`${name}/${store}`] = keys.map((key, i) => [short(key), short(values[i])]);
    }
    database.close();
  }
  return out;
});
const menu = async (top, item) => {
  await page.getByText(top, { exact: true }).first().click();
  await page.waitForTimeout(800);
  await page.locator('[role^="menuitem"]', { hasText: item }).first().click({ timeout: 8000 });
  await page.waitForTimeout(1500);
};
const download = async (action, name) => {
  const wait = page.waitForEvent("download", { timeout: 30000 }).catch(() => null);
  await action();
  const file = await wait;
  if (!file) return { file: null, ...(await look(page)) };
  await file.saveAs(`${out}/${name}-${file.suggestedFilename()}`);
  return { file: file.suggestedFilename(), path: `${out}/${name}-${file.suggestedFilename()}` };
};
const drawing = (name) => download(async () => {
  await menu("File", "Export Drawing");
  await page.getByText("Execute", { exact: false }).last().click({ timeout: 8000 }).catch(async () => page.mouse.click(752, 803));
}, name);

try {
  await page.goto(`${base}#/generation2d`, { timeout: 60000 });
  report.settled = await settle(page, 60000);
  report.drawingSettled = await drawing("settled");
  await page.screenshot({ path: `${out}/drawing-settled.png` });
  await page.reload();
  await settle(page, 60000);
  await page.mouse.move(110, 483); await page.mouse.down(); await page.mouse.move(128, 483, { steps: 5 }); await page.mouse.up();
  await page.waitForTimeout(20000);
  report.drawingMoved = await drawing("moved");
  await page.screenshot({ path: `${out}/drawing-moved.png` });
  await page.reload();
  await settle(page, 60000);
  report.document = await download(() => menu("File", "Export Document"), "document");
  report.before = await stored();
  errors.length = 0;
  const chooser = page.waitForEvent("filechooser", { timeout: 20000 });
  await menu("File", "Import Document");
  await (await chooser).setFiles(report.document.path);
  report.imported = await settle(page, 45000);
  report.afterImport = await stored();
  report.firstErrors = errors.slice(0, 6);
  await page.screenshot({ path: `${out}/imported.png` });
  await page.reload();
  report.reloaded = await settle(page, 60000);
  report.afterReload = await stored();
  report.errors = [...new Set(errors.map((e) => e.slice(0, 300)))].slice(0, 12);
  await page.screenshot({ path: `${out}/reloaded.png` });
} catch (error) {
  report.failure = String(error).slice(0, 400);
  report.errors = errors.slice(0, 8);
}
await context.close();
writeFileSync(`${out}/report.json`, JSON.stringify(report, null, 1));
console.log(JSON.stringify({ drawingSettled: report.drawingSettled, drawingMoved: report.drawingMoved, firstErrors: report.firstErrors?.slice(0, 2), failure: report.failure }));
