/** 🔤️ The DOM text overlay follows the published edit: it reports typing once composed, keeps its own value across echoes and ends each session once. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import opentype from "opentype.js";
import { afterEach, expect, it, vi } from "vitest";
import corpus from "../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/🔤️text-overlay/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import { Canvas2dTextOverlay } from "../../🔤️text-overlay/🟦️.tsx";

afterEach(cleanup);

const anta = () => {
  const bytes = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../../🛍️products/📓️print/🖼️assets/🔤️font/🅰️anta/🅰️Anta-Regular.ttf"));
  return opentype.parse(bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength));
};

/** 🗂️ As a canvas publishes it: its tool's meta layer first, the edit on a meta layer of its own behind the picture. */
const layers = (textEdit: unknown) => JSON.stringify([{ id: "meta:utility", role: "meta", utility: "select" }, { id: "frame", kind: "path" }, { id: "meta:text-edit", role: "meta", textEdit }]);
const mount = (textEdit: unknown) => {
  const onDispatch = vi.fn();
  const surface = { current: null as HTMLElement | null };
  const element = (value: unknown) => (
    <div ref={(node) => { surface.current = node; }}>
      <Canvas2dTextOverlay layersJson={layers(value)} camera={{ x: 0, y: 0, zoom: 2 }} viewportWidth={800} viewportHeight={600} surface={surface} onDispatch={onDispatch} />
    </div>
  );
  const view = render(element(textEdit));
  return { onDispatch, field: () => view.container.querySelector("textarea"), publish: (value: unknown) => view.rerender(element(value)) };
};

it("shows one named field placed by the camera and commits it on Escape", () => {
  const { field, onDispatch } = mount(corpus.overlay);
  const textarea = field()!;
  expect(textarea.getAttribute("aria-label")).toBe(corpus.overlay.label);
  expect(textarea.value).toBe("Hi");
  expect(document.activeElement).toBe(textarea);
  expect(textarea.style.transform).toContain("matrix(2, 0, 0, 2, 400, 300)");
  fireEvent.input(textarea, { target: { value: "Hi\nthere" } });
  fireEvent.keyDown(textarea, { key: "Escape" });
  expect(onDispatch.mock.calls).toEqual([["textEditInput", { id: "a", value: "Hi\nthere" }], ["textEditCommit", { id: "a", value: "Hi\nthere" }]]);
  expect(field()).toBeNull();
});

it("reports composed text as typed, keeps Escape for the input method and ignores echoed values", () => {
  const { field, onDispatch, publish } = mount(corpus.overlay);
  const textarea = field()!;
  fireEvent.compositionStart(textarea);
  fireEvent.input(textarea, { target: { value: "Hin" } });
  fireEvent.keyDown(textarea, { key: "Escape", isComposing: true });
  fireEvent.compositionEnd(textarea);
  publish({ ...corpus.overlay, value: "stale" });
  expect(field()).toBe(textarea);
  expect(textarea.value).toBe("Hin");
  expect(onDispatch.mock.calls).toEqual([["textEditInput", { id: "a", value: "Hin" }]]);
});

it("sends a known formatting chord with value and selection and keeps the field, its caret and selection", () => {
  const chords = [{ key: "b", action: "toggleBold" }];
  const { field, onDispatch } = mount({ ...corpus.overlay, live: true, actions: { ...corpus.overlay.actions, chords } });
  const textarea = field()!;
  textarea.setSelectionRange(0, 2);
  fireEvent.select(textarea);
  expect(fireEvent.keyDown(textarea, { key: "b", metaKey: true })).toBe(false);
  expect(fireEvent.keyDown(textarea, { key: "u", metaKey: true })).toBe(true);
  expect(onDispatch.mock.calls).toEqual([["toggleBold", { id: "a", value: "Hi", selection: [0, 2] }]]);
  expect(field()).toBe(textarea);
  expect([textarea.selectionStart, textarea.selectionEnd]).toEqual([0, 2]);
});

it("commits on a press outside and when the edit is closed by the application", () => {
  const outside = mount(corpus.overlay);
  act(() => void document.body.dispatchEvent(new MouseEvent("pointerdown", { bubbles: true })));
  expect(outside.onDispatch.mock.calls).toEqual([["textEditCommit", { id: "a", value: "Hi" }]]);
  cleanup();
  const closed = mount(corpus.overlay);
  fireEvent.input(closed.field()!, { target: { value: "kept" } });
  closed.publish({ ...corpus.overlay, closing: true });
  expect(closed.onDispatch.mock.calls.at(-1)).toEqual(["textEditCommit", { id: "a", value: "kept" }]);
  expect(closed.field()).toBeNull();
});

it("paints caret and selection on the engine lines and moves by them", () => {
  const font = anta(), scale = corpus.overlay.style.fontSize / font.unitsPerEm;
  const glyphsOnly = { kerning: true, features: { liga: false, rlig: false } };
  const texts = [{ offset: 0, text: "ab " }, { offset: 3, text: "cd" }, { offset: 6, text: "" }, { offset: 7, text: "ef" }];
  const lines = texts.map(({ offset, text }, index) => {
    const glyphs = [...text].map((character) => font.charToGlyph(character));
    let x = 0;
    const stops = [{ offset, x }];
    glyphs.forEach((glyph, at) => {
      x += (glyph.advanceWidth! + (at + 1 < glyphs.length ? font.getKerningValue(glyph, glyphs[at + 1]!) : 0)) * scale;
      stops.push({ offset: offset + at + 1, x });
    });
    return { top: index * 20, height: 20, stops };
  });
  const width = (text: string) => font.getAdvanceWidth(text, corpus.overlay.style.fontSize, glyphsOnly);
  const expected = [[0, 0, width("ab "), 20], [0, 20, width("cd") + 5, 20], [0, 40, 5, 20], [0, 60, width("ef"), 20]];
  const { field } = mount({ ...corpus.overlay, value: "ab cd\n\nef", lines });
  const textarea = field()!;
  const pieces = () => [...textarea.parentElement!.querySelectorAll("polygon[data-selection]")].map((piece) => piece.getAttribute("points")!.split(" ").flatMap((corner) => corner.split(",").map(Number)));
  const caret = () => [...textarea.parentElement!.querySelectorAll("line[data-caret]")].map((line) => ["x1", "y1", "x2", "y2"].map((name) => Number(line.getAttribute(name))));
  const close = (actual: number[][], wanted: number[][]) => {
    expect(actual.length).toBe(wanted.length);
    actual.forEach((row, at) => row.forEach((value, column) => expect(value).toBeCloseTo(wanted[at]![column]!, 3)));
  };
  close(pieces(), expected.map(([x, y, w, h]) => [x!, y!, x! + w!, y!, x! + w!, y! + h!, x!, y! + h!]));
  textarea.setSelectionRange(1, 1);
  fireEvent.keyDown(textarea, { key: "ArrowDown" });
  expect([textarea.selectionStart, textarea.selectionEnd]).toEqual([4, 4]);
  close(caret(), [[width("c"), 20, width("c"), 40]]);
  fireEvent.keyDown(textarea, { key: "End", shiftKey: true });
  expect([textarea.selectionStart, textarea.selectionEnd]).toEqual([4, 5]);
});

it("blinks the caret and holds it still under reduced motion", () => {
  vi.useFakeTimers();
  try {
    for (const reduced of [false, true]) {
      vi.stubGlobal("matchMedia", (query: string) => ({ matches: reduced && query.includes("reduced-motion"), media: query, addEventListener: () => {}, removeEventListener: () => {} }));
      const { field } = mount({ ...corpus.overlay, lines: corpus.layout });
      field()!.setSelectionRange(1, 1);
      fireEvent.keyUp(field()!);
      const caret = () => field()!.parentElement!.querySelector("line[data-caret]");
      expect(caret()).not.toBeNull();
      act(() => void vi.advanceTimersByTime(530));
      expect(caret() === null).toBe(!reduced);
      cleanup();
    }
  } finally {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  }
});

it("puts a value beyond the limit back and reports it as refused", () => {
  const { field, onDispatch } = mount({ ...corpus.overlay, limit: 6 });
  const textarea = field()!;
  fireEvent.input(textarea, { target: { value: "Hi ü" } });
  fireEvent.input(textarea, { target: { value: "Hi ü pasted" } });
  expect(textarea.value).toBe("Hi ü");
  expect(onDispatch.mock.calls).toEqual([["textEditInput", { id: "a", value: "Hi ü" }], ["textEditInput", { id: "a", value: "Hi ü", refused: true }]]);
  fireEvent.paste(textarea, { clipboardData: { getData: () => "too long" } });
  expect(textarea.value).toBe("Hi ü");
  expect(onDispatch.mock.calls.at(-1)).toEqual(["textEditInput", { id: "a", value: "Hi ü", refused: true }]);
});

it("edits along a curved baseline: pieces, a normal caret and presses by arc length", () => {
  const { field } = mount({ ...corpus.overlay, value: "abc", lines: corpus.curve.lines });
  const textarea = field()!, svg = textarea.parentElement!;
  expect(textarea.style.pointerEvents).toBe("none");
  expect(svg.querySelectorAll("polygon[data-selection]").length).toBe(3);
  fireEvent.mouseDown(svg.querySelector("[data-text-hit]")!, { button: 0, detail: 1, clientX: 400 + 2 * 14, clientY: 300 + 2 * 11 });
  expect([textarea.selectionStart, textarea.selectionEnd]).toEqual([3, 3]);
  const line = svg.querySelector("line[data-caret]")!;
  expect(["x1", "y1", "x2", "y2"].map((name) => Number(line.getAttribute(name)))).toEqual([20, 10, 10, 10]);
});

it("hands the wheel to the canvas under it", () => {
  const onWheel = vi.fn((event: Event) => (event as WheelEvent).deltaY);
  const surface = { current: null as HTMLElement | null };
  const view = render(
    <div ref={(node) => { surface.current = node; }}>
      <canvas />
      <Canvas2dTextOverlay layersJson={layers(corpus.overlay)} camera={{ x: 0, y: 0, zoom: 1 }} viewportWidth={800} viewportHeight={600} surface={surface} onDispatch={vi.fn()} />
    </div>,
  );
  view.container.querySelector("canvas")!.addEventListener("wheel", onWheel);
  fireEvent.wheel(view.container.querySelector("textarea")!, { deltaY: 40 });
  expect(onWheel).toHaveReturnedWith(40);
});
