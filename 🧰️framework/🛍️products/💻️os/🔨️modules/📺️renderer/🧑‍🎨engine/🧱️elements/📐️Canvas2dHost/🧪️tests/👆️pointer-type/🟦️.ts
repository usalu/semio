import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/👆️pointer-type.json" with { type: "json" };
import { createCanvasPointerGestureLane, modifiersForSelectionMode, pointerSample } from "../../👆️pointer-lane/🟦️.ts";

type Kind = "pen" | "touch" | null;

describe("canvas pointer type", () => {
  it.each(fixture.cases)("carries the $name pointer through the lane", async (row) => {
    const kind = row.pointer as Kind;
    const held = { shift: false, ctrl: false, meta: false, alt: false, ...(kind === null ? {} : { pointerType: kind }) };
    const sent: { action: string; args?: Record<string, unknown> }[] = [];
    const lane = createCanvasPointerGestureLane((action, args) => void sent.push({ action, args }), () => ({ width: 100, height: 100 }));
    const sample = pointerSample(1, 2, modifiersForSelectionMode(held, "additive"), { x: 3, y: 4 });
    expect(sample[2].pointerType ?? null).toBe(kind);
    lane.begin(1, pointerSample(1, 2, held, { x: 3, y: 4 }), { ...held, button: 0, width: 100, height: 100 });
    await Promise.resolve();
    expect(sent[0]?.action).toBe("canvasPointerDown");
    expect(sent[0]?.args?.pointerType ?? null).toBe(kind);
  });
});
