/** 🔬️ Why the plugin stops at boot: every console message of page and workers, page errors and failed requests during the boot. Usage: `bun probe-bootlog.ts` */
import { appendFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { inBrowser } from "../xlsx-user-grid.ts";

const out = join(import.meta.dir, "../🗑️generated/pane/bootlog");
mkdirSync(out, { recursive: true });
const log = join(out, "console.log");
writeFileSync(log, "");
const note = (line: string) => appendFileSync(log, `${line}\n`);

await inBrowser(async (j) => {
  j.page.on("console", (message) => { const text = message.text(); if (!text.startsWith("[stallprobe]")) note(`${message.type()} ${text.slice(0, 3000)}`); });
  j.page.on("pageerror", (error) => note(`pageerror ${String(error.stack ?? error).slice(0, 3000)}`));
  j.page.on("requestfailed", (request) => note(`requestfailed ${decodeURIComponent(request.url()).slice(0, 300)} ${request.failure()?.errorText}`));
  j.page.on("response", (response) => { if (response.status() >= 400) note(`status ${response.status()} ${decodeURIComponent(response.url()).slice(0, 300)}`); });
  await j.s.boot().then(() => note("BOOTED"), (error) => note(`boot failed ${String(error).slice(0, 500)}`));
})("en", "bootlog", out).catch((error) => note(`stopped ${String(error).slice(0, 500)}`));
