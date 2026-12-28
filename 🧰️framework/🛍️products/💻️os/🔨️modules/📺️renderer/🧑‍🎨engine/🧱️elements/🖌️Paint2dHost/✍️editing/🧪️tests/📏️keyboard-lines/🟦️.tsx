/** 📏️ Shift+Enter and Shift+click paint one stroke from the end of the last stroke to the pixel cursor or the clicked pixel, through the stroke commands of the pointer,
 * under the remappable chord. Neutral cases, shared with the native host: `🗺️surface/🎨️paint/🧪️tests/🧫️fixtures/📏️keyboard-lines`. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { SHELL_KEYBINDINGS, UiKeybindingsProvider, composeControlKeybindings } from "@semio-tech/ui-react";
import Ajv2020 from "ajv/dist/2020.js";
import { afterEach, describe, expect, it, vi } from "vitest";
import { PixelEditingOverlay } from "../../🟦️.tsx";
import { keyboardLinePath } from "../../⌨️keyboard/🟦️.ts";
import { retouchFits, straightRetouchEnd } from "../../🖌️tools/🟦️.ts";
import { strokeDabs } from "../../../../../../../../../../🔨️modules/🔲️pixels/🎛️adjust/🟦️.ts";
import fixture from "../../../../../../../../../../🔨️modules/🗺️surface/🎨️paint/🧪️tests/🧫️fixtures/📏️keyboard-lines/🔣️.json";
import spaceFixture from "../🧫️fixtures/✋️space/🔣️.json";
import { Vector2 } from "three";

vi.mock("@semio-tech/ui-react", async (original) => ({ ...(await original<typeof import("@semio-tech/ui-react")>()), useTranslation: () => ({ i18n: { resolvedLanguage: "en" } }) }));
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

type Press = { key: string; shift?: boolean; alt?: boolean; ctrl?: boolean; repeat?: boolean };
type Pointer = { down: number[]; drag: number[][]; shift?: boolean; alt?: boolean };
type Step = { press?: Press; line?: boolean; source?: boolean; stroke?: number[][]; pointer?: Pointer; utility?: string; tool?: string };
const point = { type: "array", items: { type: "number" }, minItems: 2, maxItems: 2 };

/** 🖌️ Mounts the shipped overlay for one tool and answers its keyboard surface and the strokes it dispatches. */
function surface(utility: string, override: string | null, size: { width: number; height: number } = fixture.document, selected: string[] = [fixture.document.layerId]) {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const { layerId } = fixture.document, { width, height } = size;
  const strokes: { action: string; args: Record<string, any> }[] = [];
  const cameras: { x: number; y: number; zoom: number }[] = [];
  const camera = { current: { x: 0, y: 0, zoom: 1 } };
  const container = document.createElement("div");
  container.getBoundingClientRect = () => ({ left: 0, top: 0, width, height }) as DOMRect;
  const overlay = (active: string) => (
    <UiKeybindingsProvider bindings={composeControlKeybindings(new Map(), override ? { [fixture.control]: override } : {})}>
      <PixelEditingOverlay documentJson={JSON.stringify({ layers: [{ kind: "pixel", id: layerId, width, height }] })} assetsJson="{}" assetExtentsJson="{}" selectionJson={JSON.stringify(selected)} activeUtility={active} brushSize={4} brushOpacity={1} brushColor="#000000" paintTarget="pixels" maskValue={255} camera={camera} container={{ current: container }} dispatch={(action, args) => { if (action === "paintStroke" || action === "retouchStroke" || action === "interactionSelect") strokes.push({ action, args: args! }); }} onWheel={() => {}} onCameraChange={(next) => { camera.current = next; cameras.push(next); }} />
    </UiKeybindingsProvider>
  );
  const view = render(overlay(utility));
  const canvas = view.getByRole("application", { name: "Image editor" });
  canvas.setPointerCapture = () => {};
  canvas.hasPointerCapture = () => false;
  const pointer = async (type: "pointerdown" | "pointermove" | "pointerup", [x, y]: number[], shift = false, alt = false, pen?: number) => { await act(async () => { canvas.dispatchEvent(new PointerEvent(type, { bubbles: true, cancelable: true, pointerId: 1, button: 0, clientX: x, clientY: y, shiftKey: shift, altKey: alt, ...(pen === undefined ? {} : { pointerType: "pen", pressure: pen }) })); }); };
  const click = async (at: Pointer) => {
    await pointer("pointerdown", at.down, at.shift, at.alt);
    for (const next of at.drag) await pointer("pointermove", next, at.shift);
    await pointer("pointerup", at.drag.at(-1) ?? at.down, at.shift, at.alt);
  };
  const use = (next: string) => view.rerender(overlay(next));
  const press = async ({ key, shift, alt, ctrl, repeat }: Press) => { await act(async () => { fireEvent.keyDown(canvas, { key, code: key, shiftKey: !!shift, altKey: !!alt, ctrlKey: !!ctrl, repeat: !!repeat }); }); };
  const points = (index: number) => strokes[index]!.args.xs.map((x: number, at: number) => [x, strokes[index]!.args.ys[at]]).filter((here: number[], at: number, all: number[][]) => at === 0 || here.join() !== all[at - 1]!.join());
  return { canvas, press, strokes, points, pointer, click, use, view, cameras };
}

for (const row of spaceFixture.cases) it(`✋️ ${row.name}`, async () => {
  const { canvas, pointer, strokes, cameras, use } = surface("paintBrush", null);
  for (const [index, event] of row.events.entries()) {
    if (event.type === "keyDown" || event.type === "keyRepeat") await act(async () => { fireEvent.keyDown(canvas, { key: " ", code: "Space", repeat: event.type === "keyRepeat" }); });
    else if (event.type === "keyUp") await act(async () => { fireEvent.keyUp(canvas, { key: " ", code: "Space" }); });
    else if (event.type === "blur") await act(async () => { fireEvent.blur(canvas); });
    else if (event.type === "escape") await act(async () => { fireEvent.keyDown(canvas, { key: "Escape", code: "Escape" }); });
    else if (event.type === "tool") await act(async () => { use(event.utility!); });
    else await pointer(event.type.toLowerCase() as "pointerdown" | "pointermove" | "pointerup", event.at!);
    expect(strokes).toHaveLength(row.strokesAfter[index]!);
  }
  expect(strokes).toHaveLength(row.strokes);
  if (row.pan) {
    const expected = new Vector2(5, 5).sub(new Vector2(9, 8));
    expect([expected.x, expected.y]).toEqual(row.pan);
    expect(cameras.some(camera => camera.x === expected.x && camera.y === expected.y)).toBe(true);
  } else expect(cameras).toHaveLength(0);
});

describe("📏️ keyboard straight lines", () => {
  it("ajv admits the neutral cases and the shell table declares the chord", () => {
    const validate = new Ajv2020().compile({ type: "object", required: ["control", "keys", "names", "document", "source", "cases", "overrides"], properties: { cases: { type: "array", minItems: 1, items: { type: "object", required: ["name", "utility", "action", "tool", "steps"], properties: { action: { enum: ["paintStroke", "retouchStroke"] }, steps: { type: "array", items: { type: "object", properties: { stroke: { type: "array", items: point, minItems: 1, maxItems: 2 } } } } } } } } });
    expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
    expect(SHELL_KEYBINDINGS[fixture.control]).toBe(fixture.keys);
    expect(keyboardLinePath([1.5, 2.5], { x: 4, y: 2 })).toEqual([[1.5, 2.5], [4.5, 2.5]]);
  });

  for (const test of fixture.cases) {
    it(test.name, async () => {
      const { press, strokes, points } = surface(test.utility, null);
      for (const step of test.steps as Step[]) {
        const before = strokes.length;
        await press(step.source ? fixture.source.react : step.press!);
        expect(strokes).toHaveLength(before + (step.stroke ? 1 : 0));
        if (!step.stroke) continue;
        expect(strokes[before]!.action).toBe(test.action);
        expect(strokes[before]!.args.tool ?? strokes[before]!.args.kind).toBe(test.tool);
        expect(points(before)).toEqual(step.stroke);
      }
      const ids = strokes.map((stroke) => stroke.args.press);
      expect(new Set(ids).size).toBe(ids.length);
      expect(strokes.every((stroke) => stroke.args.phase === undefined)).toBe(true);
    });
  }

  for (const row of fixture.overrides) {
    it(`chord ${row.keys ?? fixture.keys}, pressed ${JSON.stringify(row.press)}`, async () => {
      const { press, strokes, points, canvas } = surface("paintBrush", row.keys);
      await press({ key: "Enter" });
      for (const key of ["ArrowRight", "ArrowRight"]) await press({ key });
      await press(row.press);
      expect(points(strokes.length - 1)).toEqual(row.line ? [[8.5, 8.5], [10.5, 8.5]] : [[10.5, 8.5]]);
      expect(canvas.getAttribute("aria-description")).toContain("straight line");
    });
  }

  for (const test of fixture.clicks) {
    it(test.name, async () => {
      const { press, click, use, strokes, points } = surface(test.utility, null);
      let tool = test.tool;
      for (const step of test.steps as Step[]) {
        if (step.utility) { use(step.utility); tool = step.tool!; continue; }
        const before = strokes.length;
        if (step.pointer) await click(step.pointer);
        else await press(step.press!);
        expect(strokes).toHaveLength(before + (step.stroke ? 1 : 0));
        if (!step.stroke) continue;
        expect(strokes[before]!.args.tool ?? strokes[before]!.args.kind).toBe(tool);
        expect(strokes[before]!.args.phase).toBeUndefined();
        expect(points(before)).toEqual(step.stroke);
      }
    });
  }

  it("previews the line while Shift is held and hides it on release", async () => {
    const { click, pointer, view } = surface("paintBrush", null);
    vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
    await click({ down: fixture.preview.end, drag: [] });
    const guide = () => view.container.querySelector<SVGPathElement>("[data-line-preview]")!;
    await pointer("pointermove", fixture.preview.hover, true);
    expect(guide().style.display).toBe("");
    expect(guide().getAttribute("d")).toBe(`M ${fixture.preview.end.join(" ")} L ${fixture.preview.hover.join(" ")}`);
    await act(async () => { fireEvent.keyUp(window, { key: "Shift", shiftKey: false }); });
    expect(guide().style.display).toBe("none");
    await act(async () => { fireEvent.keyDown(window, { key: "Shift", shiftKey: true }); });
    expect(guide().style.display).toBe("");
  });

  it("leaves a selection tool's Shift+click to the selection", async () => {
    const { click, strokes } = surface("selectMarquee", null);
    await click({ down: [2.5, 2.5], drag: [[8.5, 8.5]], shift: true });
    expect(strokes).toHaveLength(0);
  });

  for (const test of fixture.long.cases) {
    it(`a line across 8000 pixels is one two-point ${test.tool} stroke`, async () => {
      const { click, strokes, points } = surface(test.utility, null, fixture.long.document);
      await click({ down: fixture.long.from, drag: [] });
      await click({ down: fixture.long.to, drag: [], shift: true });
      expect(strokes).toHaveLength(2);
      expect(strokes[1]!.action).toBe(test.action);
      expect(strokes[1]!.args.tool ?? strokes[1]!.args.kind).toBe(test.tool);
      expect(points(1)).toEqual([fixture.long.from, fixture.long.to]);
    });
  }

  it("paints a retouch line past what one edit carries up to there", () => {
    for (const row of fixture.reach) {
      const from = row.from as [number, number], end = straightRetouchEnd(from, row.to as [number, number], row.size);
      expect(end[0]).toBeCloseTo(row.end[0]!, 6);
      expect(end[1]).toBeCloseTo(row.end[1]!, 6);
      expect(retouchFits([from, end], Math.max(1, row.size / 8), 1)).toBe(true);
      const sixteenths = [from, end].map((here) => [Math.round(here[0] * 16), Math.round(here[1] * 16)] as [number, number]);
      expect(() => strokeDabs({ points: sixteenths, size: row.size * 16, hardness: 255, strength: 255 })).not.toThrow();
    }
  });

  it("gives a Shift+click line the pen's pressure, and a mouse or key line full strength", async () => {
    const { pointer, press, strokes } = surface("paintBrush", null);
    const { from, to, pen } = fixture.pressure;
    const tap = async (at: number[], shift: boolean, held?: number) => {
      await pointer("pointerdown", at, shift, false, held);
      await pointer("pointerup", at, shift, false, held === undefined ? undefined : 0);
    };
    await tap(from, false, 1);
    await tap(to, true, pen);
    expect(strokes[1]!.args.ps.slice(0, 2)).toEqual([pen, pen]);
    await tap(from, true);
    expect(strokes[2]!.args.ps).toBeUndefined();
    await tap(to, false, pen);
    await press({ key: "Enter", shift: true });
    expect(strokes[4]!.args.ps).toBeUndefined();
  });
});

describe("🎯️ painting with nothing selected", () => {
  it("selects the topmost paintable layer and paints on it", async () => {
    const { click, strokes } = surface("paintBrush", null, fixture.document, []);
    await click({ down: [4, 4], drag: [[12, 4]] });
    expect(strokes.map((stroke) => stroke.action)).toEqual(["interactionSelect", "paintStroke"]);
    expect(JSON.stringify(strokes[0]!.args)).toContain(fixture.document.layerId);
    expect(strokes[1]!.args.layerId).toBe(fixture.document.layerId);
  });

  it("leaves Delete without a target, so no layer nobody chose is cleared", async () => {
    const { press, strokes } = surface("paintBrush", null, fixture.document, []);
    await press({ key: "Delete" });
    expect(strokes).toEqual([]);
  });
});
