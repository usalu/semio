/** 🤫️ A chart, plain or with a readout, sends the app nothing while the pointer moves over it. */
import { describe, expect, it, vi } from "vitest";
import fixture from "../../../../../../🔌️plugin/🪟️window-kits/📈️chart/🎯️readout/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";

const card = { id: "card", kind: "path", segments: [{ kind: "move", to: [0, 0] }, { kind: "line", to: [640, 320] }] };

function sentOnMove(metas: readonly unknown[]): string[] {
  vi.stubGlobal("requestAnimationFrame", () => 0);
  const sent: string[] = [];
  const session = new JsonLayersCanvasSession(() => JSON.stringify([card, ...metas]), { x: 320, y: 160, zoom: 1 }, () => {}, (action) => { sent.push(action); return Promise.resolve(); });
  session.setSize(640, 320, 1);
  session.pointerMove(100, 100);
  session.pointerMove(200, 120);
  return sent;
}

describe("chart pointer moves", () => {
  it("stay in the host over a plain chart", () => expect(sentOnMove([fixture.quiet])).toEqual([]));

  it.each(fixture.charts)("stay in the host over $case", ({ records }) => expect(sentOnMove(records)).toEqual([]));

  it("would reach the app without the record", () => expect(sentOnMove([])).toContain("canvasPointerMove"));
});
