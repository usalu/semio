import { chromium } from "./journey-kit.ts";

/** 🔬️ Diagnostic driver: does the headless shell block the page main thread when it creates a plain Worker (and a module worker) from the dev host origin? */
const browser = await chromium.launch({ channel: process.env.DIAG_CHANNEL as "chromium" | undefined });
const page = await browser.newPage();
await page.goto(`${process.env.PDF_PANE_URL}🔌️plugin-modules/🧵️shard/🟨️shard-worker.js`).catch(error => console.log("goto", String(error).slice(0, 100)));
const quick = <T>(promise: Promise<T>) => Promise.race([promise, Bun.sleep(5000).then(() => "TIMEOUT")]);
console.log("plain", await quick(page.evaluate(() => { const worker = new Worker(URL.createObjectURL(new Blob(["postMessage(1)"]))); return new Promise(resolve => { worker.onmessage = () => resolve("worker ok"); }); })));
console.log("shard", await quick(page.evaluate(() => new Promise(resolve => { const worker = new Worker("/🔌️plugin-modules/🧵️shard/🟨️shard-worker.js"); worker.onerror = event => resolve("error " + event.message); worker.onmessage = event => resolve("msg " + JSON.stringify(event.data).slice(0, 100)); setTimeout(() => resolve("created, silent"), 3000); }))));
console.log("module worker", await quick(page.evaluate(() => new Promise(resolve => { const worker = new Worker("/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🟦️.ts?worker_file&type=module", { type: "module" }); worker.onerror = event => resolve("error " + event.message); worker.onmessage = event => resolve("msg " + JSON.stringify(event.data).slice(0, 100)); setTimeout(() => resolve("created, silent"), 3000); }))));
console.log("eval after", await quick(page.evaluate(() => 3)));
await browser.close();
process.exit(0);
