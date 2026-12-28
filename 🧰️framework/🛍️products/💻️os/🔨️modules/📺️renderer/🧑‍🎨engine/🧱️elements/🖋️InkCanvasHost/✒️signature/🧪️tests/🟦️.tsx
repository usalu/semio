// @vitest-environment jsdom
/** ✒️ The ink signature model and its mounted control against the shared fixtures, with Ajv and d3-path as independent oracles. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import Ajv from "ajv";
import { path as d3Path } from "d3-path";
import { createElement } from "react";
import { afterEach, describe, expect, test, vi } from "vitest";
import schema from "../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/🧬️schema/✒️ink-signature/🔣️.json";
import fixture from "../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/🧪️tests/✒️ink-signature/🧫️fixtures/🔣️.json";
import { appendInkStroke, INK_SIGNATURE_LIMITS, normalizeInkStroke, parseInkSignature, simplifyInkStroke, typedInkSignature, undoInkStroke, inkStrokePath, type InkSignatureValue } from "../🟦️.ts";
import { InkSignatureView } from "../🖼️view/🟦️.tsx";

const valid = new Ajv({ strict: false }).compile(schema);
const pairs = (stroke: readonly number[]) => Array.from({ length: stroke.length / 2 }, (_, index) => [stroke[2 * index]!, stroke[2 * index + 1]!] as const);
const distance = ([px, py]: readonly [number, number], [ax, ay]: readonly [number, number], [bx, by]: readonly [number, number]) => {
  const dx = bx - ax, dy = by - ay, length = dx * dx + dy * dy, t = length === 0 ? 0 : Math.max(0, Math.min(1, ((px - ax) * dx + (py - ay) * dy) / length));
  return Math.hypot(px - ax - t * dx, py - ay - t * dy);
};

describe("model", () => {
  test("every fixture document is schema-valid and parses back", () => {
    for (const row of fixture.documents) {
      expect(valid(row.document), JSON.stringify(valid.errors)).toBe(true);
      expect(parseInkSignature(JSON.stringify(row.document))).toEqual(row.document);
    }
    for (const broken of [undefined, "", "{", "{\"schema\":\"ink.document\",\"blocks\":[]}"]) expect(parseInkSignature(broken)).toBeNull();
  });

  test("simplification matches the fixtures and never leaves the tolerance", () => {
    for (const row of fixture.simplify) expect(simplifyInkStroke(row.input, row.tolerance), row.name).toEqual(row.output);
    const wave = Array.from({ length: 2000 }, (_, index) => [index % 600, Math.round(100 + 80 * Math.sin(index / 37))]).flat();
    const simple = simplifyInkStroke(wave, 1.2);
    expect(simple.length).toBeLessThan(wave.length / 4);
    const line = pairs(simple);
    for (const point of pairs(wave)) expect(Math.min(...line.slice(1).map((end, index) => distance(point, line[index]!, end)))).toBeLessThanOrEqual(1.2001);
  });

  test("normalizes pointer samples and bounds one stroke", () => {
    for (const row of fixture.normalize) expect(normalizeInkStroke(row.samples as [number, number][], row.width, row.height), row.name).toEqual(row.stroke);
    const scribble = Array.from({ length: 6000 }, (_, index) => [(index * 97) % 600, (index * 53) % 200] as [number, number]);
    expect(normalizeInkStroke(scribble, 600, 200).length / 2).toBeLessThanOrEqual(INK_SIGNATURE_LIMITS.maxStrokePoints);
  });

  test("appends, undoes and reports each bound", () => {
    const one = appendInkStroke(null, [1, 2, 3, 4]);
    expect(one).toEqual({ value: { width: 600, height: 200, strokes: [[1, 2, 3, 4]] } });
    const value = (one as { value: InkSignatureValue }).value;
    expect(undoInkStroke(value)).toBeNull();
    expect(undoInkStroke((appendInkStroke(value, [5, 6]) as { value: InkSignatureValue }).value)).toEqual(value);
    const many = { width: 600, height: 200, strokes: Array.from({ length: INK_SIGNATURE_LIMITS.maxStrokes }, () => [1, 1]) };
    expect(appendInkStroke(many, [1, 1])).toEqual({ limit: "strokes" });
    const long = { width: 600, height: 200, strokes: Array.from({ length: 12 }, () => Array.from({ length: 300 }, (_, index) => 100 + (index % 2))) };
    let held: InkSignatureValue = long, limit: string | undefined;
    for (let round = 0; round < 20 && !limit; round += 1) {
      const next = appendInkStroke(held, long.strokes[0]!);
      if ("limit" in next) limit = next.limit;
      else held = next.value;
    }
    expect(limit).toBe("size");
    expect(new TextEncoder().encode(JSON.stringify(held)).length).toBeLessThanOrEqual(INK_SIGNATURE_LIMITS.maxBytes);
  });

  test("draws paths exactly as d3-path does", () => {
    for (const stroke of [[0, 0, 10, 5, 20, 0], [7, 7]]) {
      const oracle = d3Path(), [first, ...rest] = pairs(stroke);
      oracle.moveTo(first![0], first![1]);
      for (const [x, y] of rest.length ? rest : [first!]) oracle.lineTo(x, y);
      expect(inkStrokePath(stroke)).toBe(oracle.toString());
    }
  });

  test("renders a typed name as strokes inside the area", () => {
    for (const row of fixture.typed) expect(typedInkSignature(row.text, row.width, row.height).value?.strokes, row.name).toEqual(row.strokes);
    const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    expect(new Set([...alphabet].map((letter) => JSON.stringify(typedInkSignature(letter, 600, 200).value?.strokes))).size).toBe(alphabet.length);
    const long = typedInkSignature("Dr. Jürgen-Maximilian O'Größenwahn, Zoé Ñúñez & Sons (Zürich)", 600, 200);
    expect(long.unsupported).toEqual([]);
    expect(valid({ schema: "ink.signature", label: "x", locale: "en", disabled: false, reduced: false, value: long.value }), JSON.stringify(valid.errors)).toBe(true);
    for (const [x, y] of long.value!.strokes.flatMap(pairs)) expect(x >= 0 && x <= 600 && y >= 0 && y <= 200).toBe(true);
    expect(new TextEncoder().encode(JSON.stringify(long.value)).length).toBeLessThanOrEqual(INK_SIGNATURE_LIMITS.maxBytes);
    expect(typedInkSignature("Ö", 600, 200).value!.strokes.length).toBe(typedInkSignature("O", 600, 200).value!.strokes.length + 2);
    expect(typedInkSignature("李 A", 600, 200).unsupported).toEqual(["李"]);
    expect(typedInkSignature("   ", 600, 200).value).toBeNull();
  });
});

describe("control", () => {
  afterEach(() => { cleanup(); vi.restoreAllMocks(); });
  const editable = fixture.documents[0]!.document;

  test("the signature groups its drawing, status, edit and name controls in adjoining rows", () => {
    const { view } = mount(editable);
    const group = view.getByRole("group");
    expect(group.hasAttribute("data-shared-border-cells")).toBe(true);
    expect(group.querySelectorAll("[data-shared-border-wrap]")).toHaveLength(2);
    expect(group.querySelector("form")?.hasAttribute("data-shared-border-cells")).toBe(true);
  });
  const mount = (document: Record<string, unknown>, onAction = vi.fn()) => {
    const view = render(createElement(InkSignatureView, { documentJson: JSON.stringify(document), onAction }));
    const area = view.container.querySelector("svg")!;
    area.getBoundingClientRect = () => ({ left: 100, top: 50, width: 300, height: 100, right: 400, bottom: 150, x: 100, y: 50, toJSON: () => ({}) });
    const pointer = (type: string, x: number, y: number, more: Record<string, unknown> = {}) => {
      const event = new MouseEvent(type, { bubbles: true, cancelable: true, clientX: x, clientY: y, button: 0 });
      Object.defineProperties(event, Object.fromEntries(Object.entries({ pointerId: 1, pointerType: "pen", ...more }).map(([key, value]) => [key, { value }])));
      act(() => { area.dispatchEvent(event); });
    };
    const update = (next: Record<string, unknown>) => view.rerender(createElement(InkSignatureView, { documentJson: JSON.stringify(next), onAction }));
    const sent = () => onAction.mock.calls.map(([action]) => ({ ...action, args: { ...action.args, valueJsonChunks: JSON.parse(action.args.valueJsonChunks.join("")) } }));
    const paths = () => [...area.querySelectorAll("path")].map((path) => path.getAttribute("d"));
    return { view, area, pointer, update, sent, paths, onAction };
  };

  for (const pointerType of ["pen", "touch", "mouse"]) test(`${pointerType} ink shows at once and commits one event per stroke`, () => {
    const { pointer, sent, paths, view } = mount(editable);
    pointer("pointerdown", 110, 60, { pointerType });
    pointer("pointermove", 150, 60, { pointerType });
    expect(paths()).toEqual(["M20,20L100,20"]);
    pointer("pointerdown", 200, 90, { pointerId: 2, pointerType });
    pointer("pointerup", 200, 90, { pointerId: 2, pointerType });
    expect(sent()).toEqual([]);
    pointer("pointerup", 160, 60, { pointerType });
    expect(sent()).toEqual([{ controllerId: "forms", action: "setTryValue", args: { key: "q1", windowId: "try-1", windowKindId: "forms-try", valueJsonChunks: { width: 600, height: 200, strokes: [[20, 20, 120, 20]] } } }]);
    pointer("pointerdown", 110, 80, { pointerType });
    pointer("pointerup", 110, 80, { pointerType });
    expect(sent()[1]!.args.valueJsonChunks.strokes).toEqual([[20, 20, 120, 20], [20, 60]]);
    expect(paths()).toHaveLength(2);
    expect(view.getByRole("status").textContent).toBe("Signed, 2 strokes");
  });

  test("keeps newer ink while an older publication arrives and follows an unrelated one", () => {
    const { pointer, update, paths } = mount(editable);
    for (const y of [60, 80]) { pointer("pointerdown", 110, y); pointer("pointerup", 160, y); }
    update({ ...editable, value: { width: 600, height: 200, strokes: [[20, 20, 120, 20]] } });
    expect(paths()).toHaveLength(2);
    update({ ...editable, value: { width: 600, height: 200, strokes: [[1, 1]] } });
    expect(paths()).toEqual(["M1,1L1,1"]);
  });

  test("drops the ink of a refused commit", async () => {
    const { pointer, paths } = mount(editable, vi.fn(() => Promise.resolve({ kind: "refused" })));
    pointer("pointerdown", 110, 60);
    pointer("pointerup", 160, 60);
    await act(async () => {});
    expect(paths()).toEqual([]);
  });

  test("a cancelled contact commits nothing", () => {
    const { pointer, sent, paths } = mount(editable);
    pointer("pointerdown", 110, 60);
    pointer("pointercancel", 160, 60);
    pointer("pointerup", 160, 60);
    expect([sent(), paths()]).toEqual([[], []]);
  });

  test("undoes the last stroke and clears, by button and by keyboard", () => {
    const signed = { ...editable, value: { width: 600, height: 200, strokes: [[1, 1], [2, 2]] } };
    const { view, sent } = mount(signed);
    fireEvent.click(view.getByRole("button", { name: "Undo last stroke" }));
    fireEvent.keyDown(view.getByRole("group"), { key: "z", ctrlKey: true });
    expect(sent().map((action) => action.args.valueJsonChunks)).toEqual([{ width: 600, height: 200, strokes: [[1, 1]] }, null]);
    cleanup();
    const second = mount(signed);
    fireEvent.click(second.view.getByRole("button", { name: "Clear signature" }));
    expect(second.sent().map((action) => action.args.valueJsonChunks)).toEqual([null]);
    expect(second.view.getByRole("status").textContent).toBe("Not signed");
  });

  test("signs by typing a name, without a pointer", () => {
    const { view, sent } = mount(editable);
    const field = view.getByRole("textbox", { name: "Type your name to sign" });
    fireEvent.change(field, { target: { value: "I" } });
    fireEvent.click(view.getByRole("button", { name: "Use typed name" }));
    expect(sent()[0]!.args.valueJsonChunks).toEqual({ width: 600, height: 200, strokes: fixture.typed[0]!.strokes });
    fireEvent.change(field, { target: { value: "李" } });
    fireEvent.click(view.getByRole("button", { name: "Use typed name" }));
    expect(sent()).toHaveLength(1);
    expect(view.getByRole("status").textContent).toContain("李");
  });

  test("signature inputs have distinct stable identities", () => {
    const first = mount(editable);
    const second = mount(editable);
    const a = first.view.container.querySelector("input")!;
    const b = second.view.container.querySelector("input")!;
    expect(a.id).toBeTruthy();
    expect(a.id).not.toBe(b.id);
    const id = a.id;
    first.update({ ...editable, label: "Updated signature" });
    expect(a.id).toBe(id);
  });

  test("speaks German and names the drawing for assistive technology", () => {
    const { view, area } = mount({ ...editable, locale: "de", label: "Unterschrift" });
    expect(view.getByRole("group", { name: "Unterschrift" })).toBeTruthy();
    expect(view.getByRole("status").textContent).toBe("Nicht unterschrieben");
    expect(area.getAttribute("aria-label")).toBe("Unterschrift: Nicht unterschrieben");
    expect(view.getByRole("button", { name: "Letzten Strich rückgängig machen" })).toBeTruthy();
    expect(view.getByRole("textbox", { name: "Zum Unterschreiben Namen eintippen" })).toBeTruthy();
  });

  test("read-only is a scalable preview and disabled takes no input", () => {
    const preview = mount(fixture.documents[1]!.document);
    expect(preview.area.getAttribute("viewBox")).toBe("0 0 600 200");
    expect(preview.paths()).toHaveLength(2);
    expect(preview.view.container.querySelectorAll("button")).toHaveLength(0);
    expect(preview.view.queryByRole("textbox")).toBeNull();
    preview.pointer("pointerdown", 110, 60);
    preview.pointer("pointerup", 160, 60);
    expect(preview.sent()).toEqual([]);
    cleanup();
    const disabled = mount({ ...editable, disabled: true });
    disabled.pointer("pointerdown", 110, 60);
    disabled.pointer("pointerup", 160, 60);
    expect(disabled.sent()).toEqual([]);
    for (const control of disabled.view.container.querySelectorAll("button, input")) expect((control as HTMLButtonElement).disabled).toBe(true);
  });

  test("says when the signature is full instead of dropping ink silently", () => {
    const full = { ...editable, value: { width: 600, height: 200, strokes: Array.from({ length: INK_SIGNATURE_LIMITS.maxStrokes }, () => [1, 1]) } };
    const { pointer, sent, view } = mount(full);
    pointer("pointerdown", 110, 60);
    pointer("pointerup", 160, 60);
    expect(sent()).toEqual([]);
    expect(view.getByRole("status").textContent).toBe("The signature is full. Undo a stroke or clear it.");
  });

  test("a reduced stored signature only offers clearing", () => {
    const { view, pointer, sent } = mount({ ...editable, reduced: true, value: { width: 600, height: 200, strokes: [[1, 1]] } });
    pointer("pointerdown", 110, 60);
    pointer("pointerup", 160, 60);
    expect(sent()).toEqual([]);
    expect((view.getByRole("button", { name: "Undo last stroke" }) as HTMLButtonElement).disabled).toBe(true);
    expect((view.getByRole("button", { name: "Clear signature" }) as HTMLButtonElement).disabled).toBe(false);
  });
});
