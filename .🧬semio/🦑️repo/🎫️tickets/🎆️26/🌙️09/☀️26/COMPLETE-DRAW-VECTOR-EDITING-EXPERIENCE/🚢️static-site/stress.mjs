/** 🔁️ Starts a served release cold many times in one browser and stops at the first start without a drawing surface, keeping console, worker messages, requests and a picture of what the visitor sees. `STRESS_PROFILE` names a folder for a fresh disk profile per start, as a visitor has; without it storage lives in memory. */
import { createRequire } from "node:module";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const [origin, out, runs = "20", throttleFrom = "11", rate = "4", budget = "90"] = process.argv.slice(2);
if (!origin || !out) throw Error("usage: stress.mjs <origin> <out-folder> [runs] [first-cpu-throttled-run] [cpu-rate] [seconds-per-start]");
const repository = resolve(fileURLToPath(new URL(".", import.meta.url)), "../../../../../../../..");
const { chromium } = createRequire(resolve(repository, "package.json"))("playwright");
mkdirSync(out, { recursive: true });
const shared = process.env.STRESS_PROFILE ? undefined : await chromium.launch();
try {
  for (let run = 1; run <= Number(runs); run++) {
    const settings = { locale: "en-GB", viewport: { width: 1440, height: 900 } };
    if (process.env.STRESS_PROFILE) rmSync(process.env.STRESS_PROFILE, { recursive: true, force: true });
    const context = shared ? await shared.newContext(settings) : await chromium.launchPersistentContext(process.env.STRESS_PROFILE, settings);
    const log = [], pending = new Map(), start = Date.now(), say = line => log.push(`${String(Date.now() - start).padStart(6)} ${line.slice(0, 600)}`);
    await context.addInitScript(() => {
      const kind = data => { try { return typeof data === "object" && data ? String(data.kind ?? data.type ?? data.tag ?? Object.keys(data).slice(0, 4).join()) + (data.status ? ` ${data.status}` : "") : typeof data; } catch { return "?"; } };
      const Native = window.Worker;
      let next = 0;
      window.__traffic = [];
      const note = line => { window.__traffic.push(`${Math.round(performance.now())} ${line}`); if (window.__traffic.length > 600) window.__traffic.splice(100, 100); };
      window.Worker = class extends Native {
        constructor(url, options) {
          super(url, options);
          const id = ++next, name = decodeURIComponent(String(url)).split("/").pop().slice(0, 60);
          note(`worker ${id} started ${name}`);
          this.addEventListener("message", event => note(`worker ${id} → page ${kind(event.data)}`));
          this.addEventListener("error", event => note(`worker ${id} error ${event.message}`));
          this.addEventListener("messageerror", () => note(`worker ${id} messageerror`));
          const post = this.postMessage.bind(this);
          this.postMessage = (data, transfer) => { note(`page → worker ${id} ${kind(data)}`); return post(data, transfer); };
        }
      };
    });
    const page = await context.newPage();
    const throttled = run >= Number(throttleFrom);
    if (throttled) await (await context.newCDPSession(page)).send("Emulation.setCPUThrottlingRate", { rate: Number(rate) });
    page.on("console", message => say(`console.${message.type()} ${message.text()}`));
    page.on("pageerror", error => say(`pageerror ${error.stack ?? error}`));
    page.on("crash", () => say("page crashed"));
    page.on("worker", worker => { say(`worker ${decodeURIComponent(worker.url()).slice(-70)}`); worker.on("close", () => say(`worker closed ${decodeURIComponent(worker.url()).slice(-70)}`)); });
    context.on("serviceworker", worker => say(`service worker ${worker.url().slice(-40)}`));
    context.on("request", request => pending.set(request, Date.now() - start));
    context.on("requestfinished", request => { say(`got ${pending.get(request)}→ ${decodeURIComponent(request.url()).slice(-90)}`); pending.delete(request); });
    context.on("requestfailed", request => { say(`FAILED ${request.failure()?.errorText} ${decodeURIComponent(request.url()).slice(-90)}`); pending.delete(request); });
    await page.goto(origin, { waitUntil: "commit" });
    const shown = await page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas').first().waitFor({ state: "visible", timeout: Number(budget) * 1000 }).then(() => Date.now() - start, () => undefined);
    console.log(`[stress] run ${run}${throttled ? ` cpu×${rate}` : ""}: canvas ${shown ?? "NONE"} ms`);
    if (shown === undefined) {
      await page.screenshot({ path: resolve(out, `run-${run}.png`), timeout: 30000 }).catch(error => say(`no screenshot ${error}`));
      const text = await page.locator("body").innerText({ timeout: 30000 }).catch(error => `no text ${error}`);
      const traffic = await page.evaluate(() => window.__traffic).catch(error => [`no traffic ${error}`]);
      writeFileSync(resolve(out, `run-${run}.log`), [`visitor sees: ${text.replace(/\s+/g, " ").slice(0, 1500)}`, "", "--- pending requests", ...[...pending].map(([request, at]) => `${at} ${decodeURIComponent(request.url()).slice(-100)}`), "", "--- worker traffic", ...traffic, "", "--- page", ...log].join("\n"));
      console.log(`[stress] visitor sees: ${text.replace(/\s+/g, " ").slice(0, 400)}`);
      process.exitCode = 1;
      await context.close();
      break;
    }
    await context.close();
  }
} finally {
  await shared?.close();
  if (process.env.STRESS_PROFILE) rmSync(process.env.STRESS_PROFILE, { recursive: true, force: true });
}
