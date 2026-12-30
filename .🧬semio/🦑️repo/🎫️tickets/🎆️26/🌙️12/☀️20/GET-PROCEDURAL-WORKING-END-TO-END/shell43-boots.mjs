/** 🔢️ Cold boots of a served site, counting drawing-scene deadlines sent to workers, refusals seen and console errors: `shell43-boots.mjs <out.jsonl> <runs> <route>...`; a route "2d>3d" switches editors, "de:2d" picks German; serve on 127.0.0.1:6199. */
import { createRequire } from "node:module";
import { appendFileSync } from "node:fs";
const require = createRequire(new URL("../../../../../../../package.json", import.meta.url));
const { chromium } = require("playwright-core");
const [out, runs, ...routes] = process.argv.slice(2);
const probe = () => {
  window.__seen = { deadlines: 0, refusals: 0 };
  const has = (value, words, depth = 0) => {
    if (depth > 6 || value == null) return false;
    if (typeof value === "string") return words.every((word) => value.includes(word));
    if (value instanceof ArrayBuffer) value = new Uint8Array(value);
    if (ArrayBuffer.isView(value)) return value.byteLength < 200000 && has(new TextDecoder().decode(value.slice()), words, depth);
    if (typeof value === "object") return Object.values(value).some((entry) => has(entry, words, depth + 1));
    return false;
  };
  for (const prototype of [Worker.prototype, MessagePort.prototype]) {
    const send = prototype.postMessage;
    prototype.postMessage = function (message, ...rest) {
      if (has(message, ["flowEvalResolve", "drawDeadline"])) window.__seen.deadlines++;
      if (!this.__heard) { this.__heard = true; this.addEventListener("message", (event) => { if (has(event.data, ["interactive-job.command-unmeasurable"])) window.__seen.refusals++; }); }
      return send.call(this, message, ...rest);
    };
  }
};
for (const route of routes) for (let run = 1; run <= Number(runs); run++) {
  const german = route.startsWith("de:"), path = route.replace("de:", "").split(">");
  const context = await chromium.launchPersistentContext("", { headless: true, channel: "chromium", args: ["--js-flags=--max-old-space-size=1024", "--enable-unsafe-webgpu", "--use-angle=metal"], viewport: { width: 1440, height: 900 }, colorScheme: "dark", locale: "en-US" });
  const page = context.pages()[0] ?? (await context.newPage());
  await page.addInitScript(probe);
  const errors = [];
  page.on("console", (message) => { if (message.type() === "error") errors.push(message.text().slice(0, 160)); });
  page.on("pageerror", (error) => errors.push(`pageerror ${String(error).slice(0, 160)}`));
  const row = { route, run };
  const look = () => page.evaluate(() => ({ seen: window.__seen, notices: [...new Set(document.body.innerText.match(/[^\n]*(refused|abgelehnt|could not|konnte nicht|failed to load)[^\n]{0,120}/g) ?? [])].map((n) => n.slice(0, 160)), computing: (document.body.innerText.match(/(Computing|Berechn)[^\n]*/) ?? [null])[0] }));
  try {
    await page.goto("http://127.0.0.1:6199/", { timeout: 60000 });
    if (german) { await page.getByText("Deutsch", { exact: true }).click(); await page.waitForTimeout(800); }
    await page.waitForTimeout(1500);
    for (const editor of path) {
      if (editor === path[0] && !german) await page.goto(`http://127.0.0.1:6199/#/generation${editor}`);
      else if (editor === path[0]) await page.getByText(editor === "2d" ? "Prozedural 2D öffnen" : "Prozedural 3D öffnen").click();
      else { await page.getByText(/All editors|Alle Editoren/).first().click(); await page.waitForTimeout(2000); await page.getByText(editor === "2d" ? "Open Procedural 2D" : "Open Procedural 3D").click(); }
      await page.waitForTimeout(35000);
      row[editor] = await look();
      await page.screenshot({ path: out.replace(/\.jsonl$/, `-${route.replace(/[^a-z0-9]/g, "_")}-${run}-${editor}.png`) });
    }
  } catch (error) {
    row.error = String(error).slice(0, 200);
  }
  row.errors = errors.length;
  row.kinds = [...new Set(errors.map((e) => e.slice(0, 120)))].slice(0, 6);
  await context.close();
  appendFileSync(out, `${JSON.stringify(row)}\n`);
  console.log(JSON.stringify(row));
}
