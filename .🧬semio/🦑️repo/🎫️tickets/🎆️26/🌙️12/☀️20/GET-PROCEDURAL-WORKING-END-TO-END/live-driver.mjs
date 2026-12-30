/** 🕹️ One headless Chromium that runs the script files dropped into 🗑️generated/live/in and writes each result beside it; console and page errors go to console.log; ends after 15 idle minutes or a "quit" file. */
import { createRequire } from "node:module";
import { appendFileSync, existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
const require = createRequire(new URL("../../../../../../../package.json", import.meta.url));
const { chromium } = require("playwright-core");
const root = new URL("./🗑️generated/live/", import.meta.url).pathname;
const dir = decodeURIComponent(root), inbox = `${dir}in`;
mkdirSync(inbox, { recursive: true });
const started = Date.now(), seconds = () => ((Date.now() - started) / 1000).toFixed(1);
const context = await chromium.launchPersistentContext("", { headless: true, channel: "chromium", args: ["--js-flags=--max-old-space-size=1024", "--enable-unsafe-webgpu", "--use-angle=metal"], viewport: { width: 1440, height: 900 }, colorScheme: "dark", locale: "en-US", acceptDownloads: true });
let page = context.pages()[0] ?? (await context.newPage());
const note = (line) => appendFileSync(`${dir}console.log`, `${seconds()} ${line}\n`);
const watch = (target) => {
  target.on("console", (message) => { if (["error", "warning"].includes(message.type())) note(`${message.type()} ${message.text().slice(0, 600)}`); });
  target.on("pageerror", (error) => note(`pageerror ${String(error.stack ?? error).slice(0, 600)}`));
};
watch(page);
context.on("response", (response) => { if (response.status() >= 400) note(`http ${response.status()} ${response.url()}`); });
context.on("requestfailed", (request) => note(`requestfailed ${request.url()} ${request.failure()?.errorText}`));
let idle = Date.now();
const AsyncFunction = Object.getPrototypeOf(async () => {}).constructor;
while (Date.now() - idle < 900000 && !existsSync(`${inbox}/quit`)) {
  const next = readdirSync(inbox).filter((name) => name.endsWith(".js")).sort()[0];
  if (!next) { await new Promise((resolve) => setTimeout(resolve, 300)); continue; }
  const source = readFileSync(`${inbox}/${next}`, "utf8");
  renameSync(`${inbox}/${next}`, `${inbox}/${next}.done`);
  let result;
  try { result = await Promise.race([new AsyncFunction("page", "context", "note", "dir", "seconds", source)(page, context, note, dir, seconds), new Promise((_, reject) => setTimeout(() => reject(new Error("command timeout")), 170000))]); }
  catch (error) { result = `ERROR ${error.message.split("\n").slice(0, 4).join(" | ")}`; }
  writeFileSync(`${inbox}/${next}.out`, typeof result === "string" ? result : JSON.stringify(result, null, 1));
  idle = Date.now();
}
await context.close();
