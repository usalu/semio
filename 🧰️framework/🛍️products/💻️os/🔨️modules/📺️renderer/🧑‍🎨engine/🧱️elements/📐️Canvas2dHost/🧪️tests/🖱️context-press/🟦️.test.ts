/** 🖱️ Ctrl with the primary button is the context-menu gesture on Apple platforms and toggles nothing there; elsewhere it modifies the selection. */
import { afterEach, describe, expect, it } from "bun:test";
import { interactionMergeFromModifiers, marqueeModeFromModifiers } from "@semio-tech/ui-react";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import fixture from "../../🎯️local-select/🧪️tests/🧫️fixtures/👆️pick-select.json";
import law from "../../../🌐️World3dHost/🧫️fixtures/🖱️context-press.json";

const original = Object.getOwnPropertyDescriptor(globalThis, "navigator");
afterEach(() => void (original && Object.defineProperty(globalThis, "navigator", original)));

describe.each(law.platforms)("on $platform", (row) => {
  const use = () => Object.defineProperty(globalThis, "navigator", { configurable: true, value: { platform: row.platform } });

  it("a ctrl press on a 2D board target", () => {
    use();
    const picks: unknown[] = [];
    const session = new JsonLayersCanvasSession(() => JSON.stringify(fixture.layers), { x: 0, y: 0, zoom: 1 }, () => {}, undefined, undefined, undefined, undefined, undefined, undefined, (args) => void picks.push(args));
    session.setSize(640, 480, 1);
    const [x, y] = fixture.points[0]!;
    session.pointerDown(320 + x!, 240 + y!, 0, false, { shift: false, ctrl: true, meta: false, alt: false });
    session.pointerUp(320 + x!, 240 + y!, { shift: false, ctrl: true, meta: false, alt: false });
    expect(picks.length > 0).toBe(row.ctrlModifies);
  });

  it("the merge a modifier asks for", () => {
    use();
    expect(marqueeModeFromModifiers({ ctrlKey: true })).toBe(row.ctrlModifies ? "subtractive" : "replace");
    expect(interactionMergeFromModifiers({ ctrlKey: true })).toBe(row.ctrlModifies ? "invertive" : "replace");
    expect(marqueeModeFromModifiers({ metaKey: true })).toBe("subtractive");
    expect(interactionMergeFromModifiers({ metaKey: true })).toBe("invertive");
  });
});
