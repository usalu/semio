/** 🔀️ Quick example picks with a trace of what reached the guest: each command with its example, each document-load effect, console errors, and picker and pool rows at the end. `CASES=five,restock,row`. usage: SOURCING_URL=… LABEL=name bun settle-switching-dec28.ts [en|de] */
import { chromium, launch, boot, faults } from "./probe-kit-dec26.ts";
import type { Page } from "playwright";

const language = process.argv[2] === "de" ? "de" : "en";
const none = language === "de" ? "Kein Beispiel" : "No example";
const label = `${process.env.LABEL ?? "switching"} ${language}`;
const browser = await chromium.launch();
const { page, context } = await launch({ locale: language === "de" ? "de-CH" : "en-GB", width: 1600, height: 1000 }, browser);
await context.addInitScript(() => {
  const trace: string[] = [];
  (window as unknown as { __trace: string[] }).__trace = trace;
  const note = (line: string) => trace.push(`${Math.round(performance.now())} ${line}`);
  const text = (bytes: unknown) => new TextDecoder().decode(bytes as Uint8Array).replace(/[^\x20-\x7e]+/g, " ");
  const Real = window.Worker;
  window.Worker = class extends Real {
    constructor(script: string | URL, options?: WorkerOptions) {
      super(script, options);
      if (!String(script).includes("shard-worker")) return;
      const post = this.postMessage.bind(this);
      this.postMessage = ((message: any, transfer?: any) => {
        const page = message?.commandPage;
        if (page?.cursor?.kind === 1) {
          const body = text(page.bytes ?? page.payload ?? []);
          const action = /(setActiveExample|evaluateGeometry|stockFromCatalogue|restock\w*|cancelTypedOperation|loadDocument\w*)/u.exec(body)?.[1];
          if (action) note(`command ${action} ${action === "setActiveExample" ? body.slice(body.indexOf("arguments"), body.indexOf("arguments") + 90) : ""}`);
        }
        post(message, transfer);
      }) as typeof this.postMessage;
      this.addEventListener("message", (event) => {
        const results = [(event as MessageEvent).data?.value].flat();
        for (const effect of results.flatMap((result: any) => result?.effects ?? [])) {
          if (effect?.tag === "load-operation-document") note("effect load-operation-document");
          if (effect?.tag === "send-message") {
            const body = text(effect.val?.payload);
            const fault = /(latest-wins[^"]{0,90}|interactive-job\.[a-z-]+|document\.loading|superseded[^"]{0,60})/u.exec(body)?.[1];
            if (fault) note(`frame ${fault}`);
          }
        }
      });
    }
  };
});
page.on("console", (message) => { if (/warn|error/u.test(message.type())) void page.evaluate((line) => (window as unknown as { __trace: string[] }).__trace.push(`${Math.round(performance.now())} console ${line}`), message.text().slice(0, 700)).catch(() => undefined); });
await boot(page);
const selector = page.locator('[id="playground.navbar.fixture"]');
const rows = () => page.locator("tbody tr[data-row-id]").count();
const summary = () => page.evaluate(() => document.body.innerText.match(/\d+ (of|von) \d+ [A-Za-zäöü]+/u)?.[0] ?? "");
const mark = (line: string) => page.evaluate((line) => (window as unknown as { __trace: string[] }).__trace.push(`${Math.round(performance.now())} ${line}`), line);
const choose = async (name: string) => {
  await mark(`pick ${name}`);
  await selector.click({ timeout: 30_000 });
  await page.getByRole("option", { name, exact: true }).click({ timeout: 30_000 });
};
const state = async (name: string, page_: Page = page) => console.log(label, name, "picker", JSON.stringify((await selector.innerText()).trim()), "rows", await rows(), "summary", JSON.stringify(await summary()), "banner", JSON.stringify(await page_.evaluate(() => [...document.querySelectorAll("[role=alert]")].map((element) => element.textContent?.slice(0, 120)).join(" | "))));
const dump = async () => { console.log((await page.evaluate(() => (window as unknown as { __trace: string[] }).__trace.splice(0))).join("\n")); };
const cases = (process.env.CASES ?? "five,restock,row").split(",");
await dump();
if (cases.includes("five")) {
  for (const name of [none, "Demo", none, "Demo", none]) await choose(name);
  await page.waitForTimeout(8_000);
  await state("five picks ending on none");
  await dump();
}
if (cases.includes("restock")) {
  await choose("Demo");
  await page.waitForTimeout(8_000);
  await state("demo");
  await mark("restock");
  await page.locator('[id$="/sourcing-pool-restock"]').click();
  await choose(none);
  await choose("Demo");
  await page.waitForTimeout(30_000);
  await state("restock, none, demo");
  await dump();
}
if (cases.includes("row")) {
  await mark("row click");
  await page.locator('tbody tr[data-row-id="wood-beams-gl24h-100x400"] td').nth(1).click({ timeout: 10_000 }).catch((error) => console.log(label, "row click failed", String(error).slice(0, 100)));
  await page.waitForTimeout(8_000);
  await state("after row click");
  console.log(label, "details", JSON.stringify(await page.evaluate(() => document.body.innerText.includes("wood-beams-gl24h-100x400") || /GL24h/u.test(document.body.innerText))));
  await dump();
}
console.log(label, "faults", JSON.stringify(faults).slice(0, 600));
await browser.close();
