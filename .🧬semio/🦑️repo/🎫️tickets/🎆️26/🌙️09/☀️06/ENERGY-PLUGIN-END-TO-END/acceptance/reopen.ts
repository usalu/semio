/** 📂️ Puts a stored document (see 98z-stored) in place of the one a visitor's browser keeps, reloads and says whether it opens.
 * usage: bun <this file> <exported folder> <work folder> <stored bytes> <its document id> [seconds] */
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready} from "./lib.ts";
import {command} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work, file] = process.argv.slice(2, 5).map(path => resolve(path)), id = process.argv[5]!;
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args: [...args, ...process.env.ENERGY_TRAPS || process.env.ENERGY_BREAK ? ["--remote-debugging-port=9338"] : []]});
if (process.env.ENERGY_TRAPS) await (await import("./crash-stack.ts")).recordTraps(9338, process.env.ENERGY_TRAPS);
let stop = () => {};
const arm = async () => {if (process.env.ENERGY_BREAK) stop = await (await import("./break-at.ts")).breakAt(9338, Number(process.env.ENERGY_BREAK), process.env.ENERGY_HITS!, Number(process.env.ENERGY_FIRST ?? process.env.ENERGY_BREAK));};
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "reopen", {count: 0});
page.on("console", (message: any) => {if (message.type() === "error") console.log("ERROR", message.text().slice(0, 9000));});
await page.goto(context.url); await ready(context); await page.waitForTimeout(3000);
await command(context, "draw-zone", {x: "20", y: "0", width: "3", depth: "3", height: "3", name: "Place"}); await page.waitForTimeout(5000);
console.log("REOPEN", await page.evaluate(async ([bytes, id]: string[]) => {
  const database: IDBDatabase = await new Promise(done => {const open = indexedDB.open("semio-site"); open.onsuccess = () => done(open.result);});
  const store = database.transaction("documents", "readwrite").objectStore("documents"), keys = store.getAllKeys(), values = store.getAll();
  await new Promise(done => {values.onsuccess = done;});
  const index = keys.result.findIndex(key => String(key).includes("autosave")), key = String(keys.result[index]), value = values.result[index], old = JSON.parse(key)[1];
  const raw = Uint8Array.from(atob(bytes!), letter => letter.charCodeAt(0));
  await new Promise(done => {store.put({...value, bytes: value.bytes instanceof ArrayBuffer ? raw.buffer : raw}, key.replaceAll(old, id!)).onsuccess = done;});
  database.close();
  let changed = 0;
  for (const name of Object.keys(localStorage)) {const text = localStorage.getItem(name)!; if (text.includes(old) || name.includes(old)) {localStorage.setItem(name.replaceAll(old, id!), text.replaceAll(old, id!)); changed++;}}
  return `${key} -> ${id}, ${raw.length} bytes, ${Object.keys(value)}, ${changed} settings`;
}, [readFileSync(file!).toString("base64"), id]));
await arm(); await page.reload(); await ready(context);
const failed = () => context.errors.some((error: string) => /could not be restored/u.test(error));
for (let second = 0; second < Number(process.argv[6] ?? 10) && !failed(); second++) await page.waitForTimeout(1000);
stop();
console.log("REOPEN", await page.evaluate(() => document.body.innerText.match(/Name: [^\n]+|Zones: \d+|Surfaces: \d+|Materials: \d+/gu)?.join(" ")));
await browser.close(); server.close(); process.exit(0);
