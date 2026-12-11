/** 🖱️ Checks the live WGPU DOM-to-worker input projection against neutral rows. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { browserFrameEventFromDom, browserFramePointerDomEvent, browserFrameEventIsReplaceable } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚚️browser-frame-transport/🖱️dom-events/🟦️.ts";
import cases from "./wgpu-pointer-wire-current.json";

test("DOM samples preserve logical position, button, modifier and ordered terminal events", () => {
  const db = new Database(":memory:");
  try {
    for (const row of cases) {
      const event = { pointerId: 7, pointerType: "mouse", offsetX: row.x, offsetY: row.y, button: row.button, pressure: 0.5, tiltX: 0, tiltY: 0, shiftKey: row.shift, ctrlKey: false, altKey: false, metaKey: false } as PointerEvent;
      const dom = browserFramePointerDomEvent(event, row.type as "pointerdown" | "pointermove" | "pointerup" | "pointercancel");
      const wire = browserFrameEventFromDom(dom, 2);
      const expected = db.query("SELECT ? AS kind, ? AS x, ? AS y, ? AS shift, ? AS button").get(row.kind, row.x, row.y, Number(row.shift), row.wireButton) as { kind: string; x: number; y: number; shift: number; button: string | null };
      expect({ kind: wire.kind, x: "x" in wire ? wire.x : null, y: "y" in wire ? wire.y : null, shift: "shift" in wire ? Number(wire.shift) : null, button: "button" in wire ? wire.button : null }).toEqual(expected);
      expect(browserFrameEventIsReplaceable(wire)).toBe(row.type === "pointermove");
    }
  } finally { db.close(); }
});
