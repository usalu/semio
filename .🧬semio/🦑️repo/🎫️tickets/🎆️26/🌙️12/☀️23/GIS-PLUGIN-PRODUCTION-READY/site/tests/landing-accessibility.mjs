/** ♿️ Checks the static landing and editor shells and the landing page language selector. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import axe from "axe-core";
import { JSDOM } from "jsdom";

const [site] = process.argv.slice(2);
if (!site) throw new Error("Usage: landing-accessibility.mjs <assembled site>");

for (const route of ["", "map/", "terrain/"]) {
  const { window } = new JSDOM(readFileSync(join(site, route, "index.html"), "utf8"), {
    url: `https://gis.semio-tech.com/${route}`,
    runScripts: "outside-only",
  });
  try {
    window.eval(axe.source);
    const report = await window.axe.run({
      runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"] },
      rules: { "color-contrast": { enabled: false }, "label-content-name-mismatch": { enabled: false } },
    });
    assert.equal(report.violations.length, 0, report.violations.map(({ id }) => id).join(", "));
    if (route === "") {
      const { document } = window;
      const mapName = document.querySelector('a[href="/map/"] h2');
      assert.equal(document.documentElement.lang, "mul");
      Object.defineProperty(window.navigator, "languages", { value: ["fr-CH"] });
      window.eval(document.querySelector("script").textContent);
      assert.equal(document.documentElement.lang, "mul");
      assert.equal(mapName.textContent.trim(), "Map Karte");
      document.querySelector('[data-language="de"]').click();
      assert.equal(document.documentElement.lang, "de");
      assert.equal(mapName.textContent, "Karte");
    }
    console.log(JSON.stringify({
      route: `/${route}`,
      passes: report.passes.length,
      incomplete: report.incomplete.map(({ id }) => id),
    }));
  } finally {
    window.close();
  }
}
