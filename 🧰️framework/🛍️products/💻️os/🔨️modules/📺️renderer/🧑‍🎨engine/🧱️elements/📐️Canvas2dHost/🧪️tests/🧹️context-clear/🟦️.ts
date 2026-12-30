/** 🧹️ A context menu on empty canvas is about the canvas: the pointer clears the selection first, the menu key and boards without a menu keep it. */
import { describe, expect, it } from "bun:test";
import { canvasContextClearV1 } from "../../🎯️local-select/🟦️.ts";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import fixture from "../🧫️fixtures/🧹️context-clear/🔣️.json" with { type: "json" };

describe("a context menu on a canvas that selects on click", () => {
  for (const row of fixture.cases) {
    it(row.name, async () => {
      globalThis.requestAnimationFrame = () => 1;
      globalThis.cancelAnimationFrame = () => undefined;
      const layers = JSON.stringify([...fixture.layers, ...(row.selected.length ? [{ role: "meta", gumball: { selectionIds: row.selected } }] : [])]);
      const session = new JsonLayersCanvasSession(() => layers, { ...fixture.camera }, () => undefined);
      session.setSize(fixture.viewport[0]!, fixture.viewport[1]!, 1);
      const target = session.contextTarget(row.pointed ? row.at[0]! : Number.NEGATIVE_INFINITY, row.pointed ? row.at[1]! : Number.NEGATIVE_INFINITY);
      const clear = await canvasContextClearV1(target, row.pointed, async () => row.ownMenu);
      expect(clear).toEqual(row.clears ? { action: "interactionSelect", args: { domainId: "handle", targets: "[]", merge: "replace", method: "pick" } } : null);
    });
  }
});
