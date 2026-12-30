/** 🔬️ Answers half a form, reloads and prints the stored window state, then submits after invalid addresses: `repo tools exec bun -- respondent-reload-probe.ts <origin>`. */
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const suite = join(root, "🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys");
const { chromium } = createRequire(join(suite, "🟦️.ts"))("@playwright/test") as typeof import("@playwright/test");
const { Forms } = await import(join(suite, "🧰️driver/🟦️.ts"));
const { journeyForm } = await import(join(suite, "🧰️driver/💾️backup/🟦️.ts"));
const [origin] = process.argv.slice(2), started = Date.now();
const log = (text: string) => console.log(`${((Date.now() - started) / 1000).toFixed(2)}s ${text}`);
const browser = await chromium.launch(), context = await browser.newContext({ locale: "en-US", baseURL: origin, viewport: { width: 1440, height: 900 } });
const page = await context.newPage();
page.on("console", message => { if (message.type() !== "debug" || /os-shell|window|config/i.test(message.text())) log(`console.${message.type()} ${message.text().slice(0, 500)}`); });
const forms = new Forms(page, "en", { annotations: [], attach: async () => {}, outputPath: (name: string) => name } as never), form = journeyForm("en");
const stored = async (label: string) => {
  const rows = await page.evaluate(async () => {
    const out: string[] = Object.entries(localStorage).filter(([, value]) => /answers|Momo|Ada/.test(value)).map(([key, value]) => `local ${key} ${value.slice(0, 600)}`);
    for (const { name, version } of await indexedDB.databases()) {
      const db = await new Promise<IDBDatabase>(done => { const request = indexedDB.open(name!, version); request.onsuccess = () => done(request.result); });
      for (const store of db.objectStoreNames) {
        const all = <T>(run: (s: IDBObjectStore) => IDBRequest<T>) => new Promise<T>(done => { const request = run(db.transaction(store).objectStore(store)); request.onsuccess = () => done(request.result); });
        const keys = await all(s => s.getAllKeys()), values = await all(s => s.getAll());
        values.forEach((value, index) => {
          const text = value instanceof Uint8Array || value instanceof ArrayBuffer ? new TextDecoder().decode(value) : JSON.stringify(value, (_, v) => v instanceof Uint8Array ? new TextDecoder().decode(v) : v);
          if (/answers|Momo|started|window/i.test(text)) out.push(`${name}/${store} ${JSON.stringify(keys[index]).slice(0, 200)} => ${text.replace(/[^\x20-\x7e]+/g, ".").slice(0, 500)}`);
        });
      }
      db.close();
    }
    return out;
  });
  for (const row of rows) log(`${label}: ${row}`);
};
const shown = async (label: string) => log(`${label}: ${(await forms.respondent.innerText()).replace(/\n+/g, " | ").slice(0, 300)}`);
try {
  await forms.open();
  await forms.restore(form);
  await forms.mode("fill");
  await forms.press("start");
  await forms.write("name", "Ada");
  await forms.choice("pet", form.definition.steps[0]!.blocks[1]!.options![0]!.label).click();
  await forms.press("next");
  await forms.write("pet-name", "Momo");
  await page.waitForTimeout(Number(process.env.RELOAD_PROBE_WAIT ?? 4000));
  await shown("before");
  await stored("before");
  await forms.reload();
  await shown("reloaded, design");
  await stored("reloaded");
  await forms.mode("fill");
  await page.waitForTimeout(3000);
  await shown("after");
  log(`value after: ${await forms.answer("pet-name").inputValue({ timeout: 3000 }).catch(() => "-")}`);
  await forms.press("back");
  await page.waitForTimeout(1500);
  log(`name after: ${await forms.answer("name").inputValue({ timeout: 3000 }).catch(() => "-")}`);
} finally {
  await page.screenshot({ path: "/private/tmp/claude-501/s/037368078642/scratchpad/dbg/reload.png" });
  await browser.close();
}
