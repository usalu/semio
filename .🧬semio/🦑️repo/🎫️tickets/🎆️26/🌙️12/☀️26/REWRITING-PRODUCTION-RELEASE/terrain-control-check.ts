import { JSDOM } from "jsdom";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const dom = new JSDOM("<!doctype html><html><body></body></html>", { url: "http://localhost" });
for (const key of ["window", "document", "navigator", "HTMLElement", "Element", "Node", "Event", "KeyboardEvent", "MutationObserver"]) Object.defineProperty(globalThis, key, { value: dom.window[key], configurable: true, writable: true });
const React = await import("react");
const { render, fireEvent, createEvent, cleanup } = await import("@testing-library/react");
const root = process.cwd() + "/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🧭️compass/";
const { createTerrainCompassStore, TERRAIN_VIEW_CHORDS } = await import(root + "🟦️.ts");
const { WorldTerrainCompass } = await import(root + "🪧️control/🟦️.tsx");
const fixture = JSON.parse(await readFile(new URL("./terrain-control-fixture.json", import.meta.url), "utf8"));
const host = document.createElement("div"); host.tabIndex = 0; document.body.append(host);
const store = createTerrainCompassStore(), asked = []; store.pilot(view => asked.push(view));
const rendered = render(React.createElement(WorldTerrainCompass, { store, locale: "en", hostRef: { current: host } }), { container: host.appendChild(document.createElement("div")) });
for (const chord of Object.values(TERRAIN_VIEW_CHORDS)) assert.ok(rendered.container.querySelector('[aria-keyshortcuts="' + chord.label + '"]'), chord.label);
for (const row of fixture) {
  asked.length = 0; if (row.outside) host.blur(); else host.focus();
  const input = row.editable ? host.appendChild(document.createElement("input")) : null;
  const target = row.outside ? document.body : input ?? host;
  if (input) input.focus();
  const event = createEvent.keyDown(target, row);
  if (row.prevented) event.preventDefault();
  fireEvent(target, event);
  input?.remove();
  assert.deepEqual(asked, row.expected ? [row.expected] : [], JSON.stringify(row));
}
cleanup(); console.log(JSON.stringify({ cases: fixture.length, result: "passed" }));
