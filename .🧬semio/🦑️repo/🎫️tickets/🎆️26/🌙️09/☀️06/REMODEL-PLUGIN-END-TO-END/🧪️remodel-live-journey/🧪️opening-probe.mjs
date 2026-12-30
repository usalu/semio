import { deepStrictEqual } from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";

const require = createRequire(`${process.cwd()}/package.json`);
const { JSDOM } = require("jsdom");
const source = readFileSync(new URL("📜️shell-steps.mjs", import.meta.url), "utf8");
const vectors = JSON.parse(readFileSync(new URL("🔣️opening-probe.json", import.meta.url), "utf8"));
const start = source.indexOf("function watchCover(");
const end = source.indexOf("/** 🙈️", start);
if (start < 0 || end < 0) throw new Error("opening probe functions are missing");
const { window } = new JSDOM("<main></main>", { url: "https://example.test/", runScripts: "outside-only" });
const { document, sessionStorage } = window;
const selectors = { band: "main", cover: "aside" };
const { watchCover, openingState } = window.eval(`${source.slice(start, end)}\n({ watchCover, openingState })`);
watchCover({ selector: selectors.cover, band: selectors.band });
for (const row of vectors) {
  if (row.resetWitness) sessionStorage.removeItem("journey-cover");
  document.querySelector(selectors.band).setAttribute("data-semio-save-state", row.status);
  document.querySelector(selectors.band).innerHTML = row.cover ? "<aside><progress value=0></progress></aside>" : "";
  await Promise.resolve();
  deepStrictEqual({ ...openingState(selectors) }, { state: row.status, stalled: false, openingComplete: row.openingComplete }, row.name);
}
console.log(`${vectors.length} opening probe transitions passed`);

for (const sentence of ["“Drawing” stopped loading. Nothing is written to it meanwhile.", "„Zeichnung“ wird nicht fertig geladen. Solange wird nichts daran gespeichert."]) {
  document.body.insertAdjacentHTML("beforeend", `<div role="alert">${sentence}</div>`);
  deepStrictEqual(openingState(selectors).stalled, true, sentence);
  document.querySelector('[role="alert"]').remove();
}
