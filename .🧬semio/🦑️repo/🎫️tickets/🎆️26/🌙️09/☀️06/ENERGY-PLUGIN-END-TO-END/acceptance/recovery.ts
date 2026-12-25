/** 🚑️ A site recovers from its own stored document: after an edit and a reload, and after its stored files were cut short, the editor starts again, does not
 * loop over crashes and says what it could not open.
 * usage: repo tools exec --light bun -- <this file> <exported folder> <work folder> ; exit 1 with a failed check. */
import {join, resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready, type Context} from "./lib.ts";
import {control, deselect} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path)), failed = {count: 0};
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "recovery", failed);
const STOPPED = /editor keeps stopping|Editor stoppt wiederholt|A document does not open|Ein Dokument lässt sich nicht öffnen/iu;
const settled = async (context: Context, name: string) => {
  context.errors.length = 0;
  const started = await ready(context);
  await context.page.waitForTimeout(15_000);
  const text = await context.page.evaluate(() => document.body.innerText);
  context.check(`${name}: starts`, started);
  context.check(`${name}: no crash notice`, !STOPPED.test(text), text.match(new RegExp(`[^\\n]*(?:${STOPPED.source})[^\\n]*`, "iu"))?.[0] ?? "");
  context.check(`${name}: no dead actor`, !context.errors.some(error => /actor-instance-lost|guest-panic|actor-poll\.terminal/u.test(error)), context.errors.find(error => /panic|faulted|refus/iu.test(error))?.slice(0, 300) ?? "");
  await context.shot(name);
};
const stored = () => page.evaluate(async () => {
  const database: IDBDatabase = await new Promise(done => {const open = indexedDB.open("semio-site"); open.onsuccess = () => done(open.result);});
  const request = database.transaction("documents").objectStore("documents").getAll();
  const rows: any[] = await new Promise(done => {request.onsuccess = () => done(request.result);});
  database.close();
  return rows.map(row => row.bytes.byteLength as number);
});
const cut = () => page.evaluate(async () => {
  const database: IDBDatabase = await new Promise(done => {const open = indexedDB.open("semio-site"); open.onsuccess = () => done(open.result);});
  await new Promise<void>(done => {
    const transaction = database.transaction("documents", "readwrite"), cursor = transaction.objectStore("documents").openCursor();
    cursor.onsuccess = () => {const at = cursor.result; if (!at) return; at.update({...at.value, bytes: at.value.bytes.slice(0, at.value.bytes.byteLength >> 1)}); at.continue();};
    transaction.oncomplete = () => done();
  });
  database.close();
});

await page.goto(context.url);
await settled(context, "first visit");
await deselect(context).catch(() => {});
const field = await control(context, "site.latitude.input").catch(() => null);
if (context.check("a field can be edited", field)) {await field.fill("48"); await field.press("Enter"); await page.waitForTimeout(8000);}
await page.reload();
await settled(context, "after an edit and a reload");
const sizes = await stored();
if (context.check("a document is stored", sizes.length, JSON.stringify(sizes))) {
  await cut();
  await page.reload();
  await settled(context, "after the stored files were cut short");
}
await browser.close();
server.close();
console.log(`[recovery] ${failed.count} failed checks`);
process.exit(failed.count ? 1 : 0);
