// ⌨️ Refused and accepted values typed with real keys, per language: field, mark, the sentence as said and what every other field of the same path shows: node site-hand-keys.mjs <url> <language en|de> <norm|path|value,value> …
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const { chromium } = await import("playwright");
const [url, language, ...cases] = process.argv.slice(2);
const harness = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "site-round-recheck.js"), "utf8");
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu"] });
for (const [norm, path, values] of cases.map(text => text.split("|"))) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1400 }, locale: language === "de" ? "de-DE" : "en-US" }), page = await context.newPage(), said = [];
  page.on("console", message => said.push(message.text()));
  try {
    await page.goto(`${url}/#din4108`);
    await page.waitForTimeout(2000);
    await page.evaluate(harness);
    const id = await page.evaluate(async ([norm, path]) => { await window.round.open(norm); window.round.state.until = performance.now() + 120000; return (await window.round.reach(path))?.id; }, [norm, path]);
    if (!id) { console.log(`## ${language} ${norm} ${path}: field not found`); await context.close(); continue; }
    const input = page.frameLocator("iframe").locator(`[id="${id}"] input`).first();
    await page.evaluate(() => {
      const view = document.querySelector("iframe").contentDocument, heard = (window.heard = new Set());
      new MutationObserver(() => { for (const node of view.querySelectorAll("[data-notice-code], [role=alert], [role=status], [data-slot=stepper-refusal], [data-slot=input-refusal]")) if (node.textContent.trim()) heard.add(`${node.dataset.noticeCode ?? ""} ${node.textContent.trim().replace(/\s+/g, " ").slice(0, 260)}`.trim()); }).observe(view.body, { subtree: true, childList: true, characterData: true, attributes: true });
    });
    const read = () => page.evaluate(id => {
      const view = document.querySelector("iframe").contentDocument, path = id.split(/field\.|norm-inputs[.-]/).pop(), input = view.getElementById(id)?.querySelector("input"), heard = [...window.heard];
      window.heard.clear();
      return { field: input?.value, marked: input?.getAttribute("aria-invalid") === "true", others: [...view.querySelectorAll("[role=treeitem]")].filter(row => row.id !== id && row.id.split(/field\.|norm-inputs[.-]/).pop() === path).map(row => row.querySelector("input")?.value), heard };
    }, id);
    console.log(`## ${language} ${norm} ${path} opened ${JSON.stringify(await read())}`);
    for (const value of values.split(",")) {
      said.splice(0);
      await input.click({ timeout: 4000 }).then(() => input.press("ControlOrMeta+a"), () => input.evaluate(node => { node.scrollIntoView({ block: "center" }); node.focus(); node.select(); }));
      await page.keyboard.type(value, { delay: 150 });
      await page.keyboard.press("Enter");
      await page.waitForTimeout(1500);
      await page.evaluate(() => window.round.quiet(12000, 3000));
      console.log(`  ${value}: ${JSON.stringify(await read())}`);
      for (const line of [...new Set(said.filter(line => /refused|undeclared|Invariant|not responding|input #/i.test(line)))].slice(0, 6)) console.log(`      console ${line.replace(/\s+/g, " ").slice(0, 260)}`);
    }
  } catch (error) {
    console.log(`## ${language} ${norm} ${path} ERROR ${error.message.split("\n")[0]}`);
  }
  await context.close().catch(() => {});
}
await browser.close();
