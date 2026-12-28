import { appendFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";

const argv = process.argv;
const flag = name => argv[argv.indexOf(name) + 1];
const journeys = resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.mjs");
{
  const output = resolve(flag("--output"));
  const { chromium } = createRequire(journeys)("playwright");
  const note = row => appendFileSync(join(output, "observed.jsonl"), JSON.stringify({ at: new Date().toISOString(), ...row }) + "\n");
  const launch = chromium.launch.bind(chromium);
  chromium.launch = async (...options) => {
    const browser = await launch(...options);
    const create = browser.newContext.bind(browser);
    let contexts = 0;
    const open = new Set(), shut = browser.close.bind(browser);
    browser.close = async (...reason) => { for (const context of [...open]) await context.close().catch(() => undefined); return shut(...reason); };
    browser.newContext = async (...settings) => {
      const context = await create(...settings), index = ++contexts;
      context.on("console", message => { if (["error", "warning"].includes(message.type())) note({ kind: "console", level: message.type(), text: message.text().slice(0, 2000), source: message.location().url }); });
      context.on("weberror", event => note({ kind: "pageerror", text: String(event.error().stack ?? event.error()).slice(0, 4000) }));
      context.on("requestfailed", request => note({ kind: "requestfailed", url: request.url(), reason: request.failure()?.errorText }));
      context.on("response", response => { if (response.status() >= 400) note({ kind: "http", status: response.status(), url: response.url() }); });
      const shoot = async name => { for (const page of context.pages()) await page.screenshot({ path: join(output, `${index}-${name}.png`), timeout: 15000 }).catch(error => note({ kind: "screenshot-failed", name, text: String(error).slice(0, 300) })); };
      context.on("page", page => { page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 90000 }).then(() => shoot("loaded"), () => undefined); });
      const close = context.close.bind(context);
      open.add(context);
      context.close = async (...reason) => { if (open.delete(context)) await shoot("final"); return close(...reason); };
      return context;
    };
    return browser;
  };
}
await import(pathToFileURL(journeys).href);
