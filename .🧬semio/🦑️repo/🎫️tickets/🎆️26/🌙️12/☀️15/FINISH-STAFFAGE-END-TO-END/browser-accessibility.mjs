import axe from "axe-core";
import { chromium } from "playwright";

const root = new URL(process.argv[2] ?? "http://127.0.0.1:18765").origin;
const routes = [
  { route: "/", heading: /Architectural Staffage Archive|Architectural staffage, drawn to scale/i, width: 1280 },
  { route: "/humans", heading: /^Humans$/, width: 390 },
  { route: "/humans/barista", heading: /^Barista$/, width: 1280 },
  { route: "/compare", heading: /^Compare$/, width: 1280 },
  { route: "/playground", heading: /^Playground$/, width: 390 },
];
const browser = await chromium.launch({ channel: "chrome", headless: true });
let violations = 0;
try {
  for (const { route, heading, width } of routes) {
    const page = await browser.newPage({ viewport: { width, height: 844 }, reducedMotion: "reduce", locale: "en-US" });
    await page.goto(root + "/#" + route, { waitUntil: "domcontentloaded" });
    await page.getByRole("heading", { name: heading }).first().waitFor();
    await page.evaluate(axe.source);
    const results = await page.evaluate(async () => (await globalThis.axe.run(document, { runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"] } })).violations.map(({ id, impact, nodes }) => ({ id, impact, nodes: nodes.length, examples: nodes.slice(0, 3).map(({ target, failureSummary }) => ({ target, failureSummary })) })));
    violations += results.reduce((sum, rule) => sum + rule.nodes, 0);
    console.log(JSON.stringify({ route, width, results }));
    await page.close();
  }
} finally {
  await browser.close();
}
if (violations > 0) process.exitCode = 1;
