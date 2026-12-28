/** ⌨️ Text typed after the release of a text press and before the editor arrives lands in the editor, never in a shortcut. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import cases from "../../../../🧪️tests/🪢️editor-controls/controls.json";
import corpus from "../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/🔤️text-overlay/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import { useRef } from "../../../⚛️react-port/🟦️.ts";
import { observedCameraRefV1 } from "../../📷️camera-math/🟦️.ts";
import { Canvas2dTextOverlay, parseCanvas2dTextOverlay } from "../../🔤️text-overlay/🟦️.tsx";
import { CANVAS_TYPE_AHEAD_MILLISECONDS, canvasTextAheadV1, useCanvasTypeAheadV1 } from "../../🔤️type-ahead/🟦️.tsx";

afterEach(cleanup);

const layers = (textEdit?: unknown, meta: object = { textAhead: true }) => JSON.stringify([{ id: "meta:utility", role: "meta", ...meta, textEdit }]);
const camera = observedCameraRefV1({ x: 0, y: 0, zoom: 1 });
const labels = { name: "Drawing", kept: "kept", retry: "retry", copy: "copy" };

function Host({ layersJson, onDispatch }: { readonly layersJson: string; readonly onDispatch: (action: string, args: Record<string, unknown>) => void }) {
  const surface = useRef<HTMLDivElement>(null);
  const typeAhead = useCanvasTypeAheadV1({ surface, camera, ahead: canvasTextAheadV1(layersJson), editing: !!parseCanvas2dTextOverlay(layersJson), labels });
  return (
    <div ref={surface} tabIndex={0}>
      <canvas />
      {typeAhead.element}
      <Canvas2dTextOverlay layersJson={layersJson} camera={{ x: 0, y: 0, zoom: 1 }} viewportWidth={800} viewportHeight={600} surface={surface} onDispatch={onDispatch} takeTyped={typeAhead.take} />
    </div>
  );
}

it("is armed by the meta layer alone", () => {
  expect(canvasTextAheadV1(layers()).release).toBe(true);
  expect(canvasTextAheadV1(JSON.stringify([{ role: "meta" }]))).toEqual({ release: false, boxes: [] });
});

it("holds the keyboard for a double press on a text alone", () => {
  const view = render(<Host layersJson={layers(undefined, { textBoxes: [[0, 0, 40, 20]] })} onDispatch={vi.fn()} />);
  const canvas = view.container.querySelector("canvas")!, buffer = view.container.querySelector<HTMLTextAreaElement>("[data-text-ahead]")!;
  fireEvent.pointerUp(canvas, { button: 0, clientX: 10, clientY: 10 });
  fireEvent.doubleClick(canvas, { button: 0, clientX: 90, clientY: 90 });
  expect(document.activeElement).not.toBe(buffer);
  fireEvent.doubleClick(canvas, { button: 0, clientX: 10, clientY: 10 });
  expect(document.activeElement).toBe(buffer);
});

it("takes focus at the release and hands the typed text to the arriving editor", () => {
  const onDispatch = vi.fn();
  const view = render(<Host layersJson={layers()} onDispatch={onDispatch} />);
  fireEvent.pointerUp(view.container.querySelector("canvas")!, { button: 0 });
  const buffer = view.container.querySelector<HTMLTextAreaElement>("[data-text-ahead]")!;
  expect(document.activeElement).toBe(buffer);
  fireEvent.input(buffer, { target: { value: "Grüße vp" } });
  view.rerender(<Host layersJson={layers(corpus.overlay)} onDispatch={onDispatch} />);
  const editor = view.container.querySelector<HTMLTextAreaElement>("[data-canvas-text-overlay]")!;
  expect(document.activeElement).toBe(editor);
  expect(editor.value).toBe("Grüße vp");
  expect(buffer.value).toBe("");
  expect(onDispatch.mock.calls).toEqual([["textEditInput", { id: "a", value: "Grüße vp" }]]);
});

it("keeps typed text when no editor arrives, offers to copy it and discards on Escape alone", async () => {
  vi.useFakeTimers();
  const writeText = vi.fn(async () => {});
  Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText } });
  try {
    const view = render(<Host layersJson={layers()} onDispatch={vi.fn()} />);
    fireEvent.pointerUp(view.container.querySelector("canvas")!, { button: 0 });
    const buffer = view.container.querySelector<HTMLTextAreaElement>("[data-text-ahead]")!;
    fireEvent.input(buffer, { target: { value: "kept text" } });
    act(() => void vi.advanceTimersByTime(CANVAS_TYPE_AHEAD_MILLISECONDS));
    expect(view.container.querySelector('[role="alert"]')?.textContent).toBe("kept");
    fireEvent.blur(buffer);
    expect(buffer.value).toBe("kept text");
    const [retry, copy] = [...view.container.querySelectorAll("button")];
    expect(copy?.parentElement?.hasAttribute("data-shared-border-wrap")).toBe(true);
    fireEvent.click(copy!);
    expect(writeText).toHaveBeenCalledWith("kept text");
    fireEvent.click(retry!);
    expect(document.activeElement).toBe(buffer);
    expect(view.container.querySelector('[role="alert"]')).toBeNull();
    fireEvent.keyDown(buffer, { key: "Escape" });
    expect(buffer.value).toBe("");
    expect(document.activeElement).toBe(view.container.firstElementChild);
  } finally {
    vi.useRealTimers();
  }
});

it("takes the focus back for a character, keeps it from every shortcut, and drops the wait on Escape or a press elsewhere", () => {
  const view = render(<Host layersJson={layers()} onDispatch={vi.fn()} />);
  const surface = view.container.firstElementChild as HTMLDivElement, buffer = view.container.querySelector<HTMLTextAreaElement>("[data-text-ahead]")!;
  const heard: string[] = [], shortcuts = (event: Event) => void heard.push((event as KeyboardEvent).key);
  document.addEventListener("keydown", shortcuts);
  try {
    fireEvent.pointerUp(view.container.querySelector("canvas")!, { button: 0 });
    surface.focus();
    fireEvent.keyDown(surface, { key: "z", metaKey: true });
    expect([document.activeElement === surface, heard]).toEqual([true, ["z"]]);
    fireEvent.keyDown(surface, { key: "Z" });
    expect([document.activeElement === buffer, heard]).toEqual([true, ["z"]]);
    surface.focus();
    fireEvent.keyDown(surface, { key: "Escape" });
    expect([buffer.value, heard]).toEqual(["", ["z"]]);
    fireEvent.keyDown(surface, { key: "v" });
    expect(heard).toEqual(["z", "v"]);
    fireEvent.pointerUp(view.container.querySelector("canvas")!, { button: 0 });
    fireEvent.pointerDown(document.body);
    surface.focus();
    fireEvent.keyDown(surface, { key: "o" });
    expect([document.activeElement === surface, heard]).toEqual([true, ["z", "v", "o"]]);
  } finally {
    document.removeEventListener("keydown", shortcuts);
  }
});

it.each(cases.keys)("leaves %s in another pane while waiting for an editor", key => {
  const view = render(<><Host layersJson={layers()} onDispatch={vi.fn()} /><input /></>);
  const other = view.container.querySelector("input")!;
  fireEvent.pointerUp(view.container.querySelector("canvas")!, { button: 0 });
  other.focus();
  expect(fireEvent.keyDown(other, { key })).toBe(true);
  expect(document.activeElement).toBe(other);
});

it("leaves keyboard focus in another pane after the empty buffer expires", () => {
  vi.useFakeTimers();
  try {
    const view = render(<><Host layersJson={layers()} onDispatch={vi.fn()} /><input /></>);
    const other = view.container.querySelector("input")!;
    fireEvent.pointerUp(view.container.querySelector("canvas")!, { button: 0 });
    other.focus();
    act(() => void vi.advanceTimersByTime(4 * CANVAS_TYPE_AHEAD_MILLISECONDS));
    expect(document.activeElement).toBe(other);
    expect(view.container.querySelector<HTMLElement>("[data-text-ahead-frame]")!.style.visibility).toBe("hidden");
  } finally {
    vi.useRealTimers();
  }
});
