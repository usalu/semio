// usage: node extract.mjs <saved profile> <out file> [origin=127.0.0.1:8793]  writes the largest stored document archive; no program is loaded.
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
import { execSync } from "node:child_process";
import { writeFileSync } from "node:fs";
const [profile, out, origin = "127.0.0.1:8793"] = process.argv.slice(2);
execSync(`rm -rf extract-profile; cp -cR '${profile}' extract-profile; rm -rf extract-profile/Singleton*`);
const context = await chromium.launchPersistentContext("./extract-profile", { channel: "chrome", headless: true });
const page = context.pages()[0] ?? (await context.newPage());
await page.route("**/*", (route) => route.fulfill({ contentType: "text/html", body: "<!doctype html>" }));
await page.goto(`http://${origin}/`);
const base64 = await page.evaluate(async () => {
  const done = (request) => new Promise((resolve, reject) => { request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
  const database = await done(indexedDB.open("semio-browser-documents"));
  const archives = await done(database.transaction("archives").objectStore("archives").getAll());
  const largest = archives.sort((a, b) => b.byteLength - a.byteLength)[0];
  let text = "";
  for (let at = 0; at < largest.length; at += 0x8000) text += String.fromCharCode(...largest.subarray(at, at + 0x8000));
  return btoa(text);
});
await context.close();
execSync("rm -rf extract-profile");
const bytes = Buffer.from(base64, "base64");
writeFileSync(out, bytes);
console.log(bytes.length, "bytes");
