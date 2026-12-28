/** 🧑‍🦯️ Runs the independent axe-core browser checks on Energy's editor and open File menu. */
import {strict as assert} from "node:assert";
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {args, chromium} from "./site-context.ts";

const [site, report, ...languages] = process.argv.slice(2);
assert.ok(site && report, "Expected the Pages directory and accessibility report path");
const variants = [{language: "en", locale: "en-GB", file: "File"}, {language: "de", locale: "de-DE", file: "Datei"}];
assert.ok(languages.every(language => variants.some(variant => variant.language === language)), "Expected en or de");
const {server, url} = await serveStaticSite(resolve(site));
const browser = await chromium.launch({headless: true, args});
try {
  const results = [];
  for (const {language, locale, file} of variants.filter(variant => !languages.length || languages.includes(variant.language))) {
    const page = await browser.newPage({locale, viewport: {width: 1600, height: 1000}});
    try {
      await page.goto(`${url}?plugin=energy`, {waitUntil: "domcontentloaded"});
      await page.locator(`html[lang="${language}"][data-semio-os-ready]`).waitFor({state: "attached", timeout: 45_000});
      await page.locator('[data-surface-id*="energy.model.3d"]').first().waitFor({state: "attached", timeout: 15_000});
      await page.addScriptTag({path: require.resolve("axe-core")});
      const scan = (view: string) => page.evaluate(async ({language, view}) => {
        const axe = (window as Window & {axe: typeof import("axe-core")}).axe;
        const result = await axe.run(document, {runOnly: {type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"]}});
        return {language, view, engine: result.testEngine, passed: result.passes.length, incomplete: result.incomplete.map(item => item.id), violations: result.violations.map(item => ({id: item.id, impact: item.impact, description: item.description, nodes: item.nodes.map(node => ({target: node.target, summary: node.failureSummary, html: node.html.slice(0, 500)}))}))};
      }, {language, view});
      results.push(await scan("editor"));
      await page.getByRole("menuitem", {name: file, exact: true}).first().click();
      await page.getByRole("menu").first().waitFor({state: "visible", timeout: 10_000});
      results.push(await scan("file menu"));
    } finally {
      await page.close();
    }
  }
  await Bun.write(report, JSON.stringify(results, null, 2) + "\n");
  for (const result of results) console.log(JSON.stringify({language: result.language, view: result.view, passed: result.passed, incomplete: result.incomplete, violations: result.violations.map(item => [item.id, item.impact, item.nodes.length])}));
  assert.ok(results.every(result => result.violations.length === 0), `Accessibility findings recorded in ${report}`);
} finally {
  await browser.close();
  await new Promise<void>(done => server.close(() => done()));
}
