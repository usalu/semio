import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { inspectGerman } from "./german-observation.mjs";

const { chromium } = createRequire(resolve("package.json"))("playwright");
const browser = await chromium.launch({ channel: process.env.NEST_BROWSER_CHANNEL || "chrome", headless: true });
const context = await browser.newContext({ locale: "de-DE" });
try {
  for (const dimension of ["2d", "3d"]) {
    const page = await context.newPage(); page.setDefaultTimeout(1000);
    const example = dimension === "2d" ? "Gebogene Schienen" : "Mischpalette mit Kartons";
    const body = dimension === "2d" ? '<input data-ui-node-key="nest-nest2d-inspector.linearCurve.control" aria-label="Zielpunkte: x,y; x,y" value="0,0;1,1">' : '<button data-ui-node-key="nest-nest3d-inspector.objective.control" aria-label="Solverziel" onclick="document.getElementById(\'subset\').hidden=false">Niedrigste Höhe</button><div id="subset" role="option" hidden>Teilmengensumme (Volumen)</div>';
    await page.setContent(`<button role="combobox" aria-label="Beispiel" onclick="document.getElementById('example').hidden=false">Beispiel</button><div id="example" role="option" hidden onclick="document.getElementById('inspection').hidden=false">${example}</div><section id="inspection" hidden>${body}</section><button onclick="document.getElementById('inspection').hidden=false">Inspektion</button>`);
    const result = await inspectGerman(page, dimension, { startupTimeout: 2000 });
    assert.equal(result.example, example); assert.match(result.language, /^de/);
    await page.close();
  }
  const english = await browser.newContext({ locale: "en-US" }), page = await english.newPage();
  await assert.rejects(() => inspectGerman(page, "2d", { startupTimeout: 500 }), /request German/);
  await english.close();
  console.log("PASS: synthetic German 2D and 3D labels; non-German context rejected");
} finally { await context.close(); await browser.close(); }
