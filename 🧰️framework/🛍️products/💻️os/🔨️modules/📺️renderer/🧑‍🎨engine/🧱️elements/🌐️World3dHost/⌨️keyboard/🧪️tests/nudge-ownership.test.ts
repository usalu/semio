import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { JSDOM } from "jsdom";
import Ajv from "ajv";
import rows from "./🧫️nudge-ownership.json";
import schema from "./🧫️nudge-ownership.schema.json";
import chords from "./🔣️.json";
import { editorBindsKeyV1, worldKeyboardNavigationV1, worldNudgeKeyV1 } from "../🟦️.ts";
import { isEditorControlTarget } from "../../../⌨️editor-input/🟦️.ts";

test("selected nudge yields configured chords and passive selections", () => {
  expect(new Ajv().validate(schema, rows)).toBe(true);
  const db = new Database(":memory:");
  try {
    const oracle = db.query("SELECT CASE WHEN ? THEN 'editor' WHEN ? AND ? AND ? AND NOT ? AND NOT ? AND ? LIKE 'Arrow%' THEN 'nudge' WHEN ? AND NOT ? AND (? LIKE 'Arrow%' OR ? IN ('+', '=', '-')) THEN 'camera' ELSE 'none' END AS owner");
    for (const row of rows) {
      const dom = new JSDOM("<div id='editor'><div id='view' tabindex='0'><span id='child'></span></div></div>");
      const document = dom.window.document, view = document.getElementById("view")!, child = document.getElementById("child")!, editor = document.getElementById("editor")!;
      const overrides = new Map(Object.entries(row.overrides ?? {}));
      const selection = { ids: row.selected ? ["object"] : [], componentIds: row.component ? ["face"] : [], interactive: row.interactive };
      let owner = "none";
      view.addEventListener("keydown", event => {
        const key = event as KeyboardEvent;
        const delta = worldNudgeKeyV1(key, key.target === view, selection, chords.bindings, overrides);
        if (delta) { owner = "nudge"; key.preventDefault(); key.stopPropagation(); }
      }, true);
      view.addEventListener("keydown", event => {
        const key = event as KeyboardEvent;
        if (key.target === view && !key.ctrlKey && !key.metaKey && !key.altKey && !key.defaultPrevented && !editorBindsKeyV1(key, chords.bindings, overrides) && worldKeyboardNavigationV1(key.key, key.shiftKey)) {
          owner = "camera"; key.preventDefault(); key.stopPropagation();
        }
      });
      editor.addEventListener("keydown", event => { if (editorBindsKeyV1(event as KeyboardEvent, chords.bindings, overrides)) owner = "editor"; });
      const event = new dom.window.KeyboardEvent("keydown", { key: row.key, shiftKey: row.shift === true, ctrlKey: row.ctrl === true, bubbles: true, cancelable: true });
      expect(editorBindsKeyV1(event, chords.bindings, overrides)).toBe(row.bound);
      (row.surface ? view : child).dispatchEvent(event);
      const expected = oracle.get(Number(row.bound), Number(row.surface), Number(row.selected), Number(row.interactive), Number(row.component === true), Number(row.ctrl === true), row.key, Number(row.surface), Number(row.ctrl === true), row.key, row.key) as { owner: string };
      expect(expected.owner).toBe(row.owner);
      expect(owner).toBe(row.owner);
      expect(event.defaultPrevented).toBe(row.owner === "nudge" || row.owner === "camera");
      dom.window.close();
    }
  } finally { db.close(); }
});

test("the extracted control selector keeps nested controls and leaves ordinary surfaces", () => {
  const dom = new JSDOM('<div id="plain"><button><span id="inside"></span></button><div role="slider" id="slider"></div><a id="link" href="/x"></a><a id="plain-link"></a></div>');
  try {
    const doc = dom.window.document;
    expect(isEditorControlTarget(doc.getElementById("inside")!)).toBe(true);
    expect(isEditorControlTarget(doc.getElementById("slider")!)).toBe(true);
    expect(isEditorControlTarget(doc.getElementById("link")!)).toBe(true);
    expect(isEditorControlTarget(doc.getElementById("plain-link")!)).toBe(false);
    expect(isEditorControlTarget(doc.getElementById("plain")!)).toBe(false);
  } finally { dom.window.close(); }
});
