/** ⌨️ Text typed after the release of a text press and before the editor arrives lands in the editor, never in a shortcut. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, it, vi } from "vitest";
import { DatabaseSync } from "node:sqlite";
import imeKeys from "../🧫️fixtures/📝️text/ime-keys.json" with { type: "json" };
import imeHandoff from "../🧫️fixtures/📝️text/ime-handoff.json" with { type: "json" };
import handoff from "../🧫️fixtures/📝️text/type-ahead-limit.json" with { type: "json" };
import keyboardPlacement from "../🧫️fixtures/📝️text/keyboard-placement.json" with { type: "json" };
import { canvasSpaceHeldV1, trackCanvasSpaceV1 } from "../../🧭️navigation/🟦️.ts";
import { CanvasNavigatorV1 } from "../../🗺️navigator/🟦️.tsx";
import navigatorFocus from "../🧫️fixtures/📝️text/navigator-focus.json" with { type: "json" };
import lateFocus from "../🧫️fixtures/📝️text/late-focus.json" with { type: "json" };
import clipboardDraft from "../🧫️fixtures/📝️text/clipboard-draft.json" with { type: "json" };
import { writeSystemClipboardText } from "../../../🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";
import cases from "../../../../🧪️tests/🪢️editor-controls/controls.json";
import corpus from "../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/🔤️text-overlay/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import { useRef } from "../../../⚛️react-port/🟦️.ts";
import { observedCameraRefV1 } from "../../📷️camera-math/🟦️.ts";
import { useCanvasKeyboardCursorV1 } from "../../🎯️keyboard-cursor/🟦️.tsx";
import { Canvas2dTextOverlay, parseCanvas2dTextOverlay } from "../../🔤️text-overlay/🟦️.tsx";
import { CANVAS_TYPE_AHEAD_MILLISECONDS, canvasTextAheadV1, useCanvasTypeAheadV1 } from "../../🔤️type-ahead/🟦️.tsx";

afterEach(cleanup);

const layers = (textEdit?: unknown, meta: object = { textAhead: true }) => JSON.stringify([{ id: "meta:utility", role: "meta", ...meta, textEdit }]);
const camera = observedCameraRefV1({ x: 0, y: 0, zoom: 1 });
const labels = { name: "Drawing", kept: "kept", tooLong: handoff.notice, late: "late", retry: "retry", resume: "continue editing", copy: "copy", copied: clipboardDraft.copied, copyFailed: clipboardDraft.failed, discard: "discard" };

function Host({ layersJson, onDispatch, onMove }: { readonly layersJson: string; readonly onDispatch: (action: string, args: Record<string, unknown>) => void; readonly onMove?: (x: number, y: number) => void }) {
  const surface = useRef<HTMLDivElement>(null);
  const published = parseCanvas2dTextOverlay(layersJson);
  const typeAhead = useCanvasTypeAheadV1({ surface, camera, ahead: canvasTextAheadV1(layersJson), editing: published !== null, labels });
  const cursor = useCanvasKeyboardCursorV1({ layersJson, camera, pointer: () => ({ pointerDown: (x, y) => onDispatch("down", { x, y }), pointerMove: (x, y) => onDispatch("move", { x, y }), pointerUp: (x, y) => onDispatch("up", { x, y }), pointerInterrupted: () => {}, moveCamera: () => {} }), onFinish: () => {}, onRelease: typeAhead.keyboardRelease });
  return (
    <div ref={surface} tabIndex={0} onKeyDown={cursor.onKeyDown}>
      <canvas
        onPointerUp={event => typeAhead.physicalPress("release", event.clientX ?? 0, event.clientY ?? 0)}
        onDoubleClick={event => typeAhead.physicalPress("double", event.clientX, event.clientY)}
      />{cursor.crosshair}
      {typeAhead.element}
      {onMove && <CanvasNavigatorV1 layersJson={layersJson} camera={camera} viewport={navigatorFocus.viewport} onMove={onMove} />}
      <Canvas2dTextOverlay published={published} camera={{ x: 0, y: 0, zoom: 1 }} viewportWidth={800} viewportHeight={600} surface={surface} onDispatch={onDispatch} prepareTyped={typeAhead.prepare} takeTyped={typeAhead.take} deferTyped={typeAhead.defer} holdsUnsettledText={typeAhead.holdsUnsettledText} />
    </div>
  );
}

it("keeps the navigator keyboard separate from drawing and delayed text input", () => {
  const dispatch = vi.fn(), move = vi.fn();
  const view = render(<Host layersJson={layers(undefined, { navigator: true, textAhead: true })} onDispatch={dispatch} onMove={move} />);
  const surface = view.container.firstElementChild as HTMLElement;
  const canvas = surface.querySelector("canvas")!;
  const map = view.getByRole("application");
  const buffer = surface.querySelector<HTMLTextAreaElement>("[data-text-ahead]")!;
  const release = trackCanvasSpaceV1(() => surface);
  try {
    map.focus();
    fireEvent.keyDown(map, { key: navigatorFocus.panKey });
    expect.soft(canvasSpaceHeldV1(surface)).toBe(false);
    fireEvent.keyUp(map, { key: navigatorFocus.panKey });
    fireEvent.pointerUp(canvas, { button: 0 });
    expect(document.activeElement).toBe(buffer);
    map.focus();
    fireEvent.keyDown(map, { key: navigatorFocus.mapKey });
    using sqlite = new DatabaseSync(":memory:");
    const result = sqlite.prepare("select json_extract(?, '$.width') * 0.1 as dx").get(JSON.stringify(navigatorFocus.viewport)) as { dx: number };
    expect(move.mock.calls).toEqual([[result.dx, 0]]);
    fireEvent.keyDown(map, { key: navigatorFocus.textKey });
    expect(document.activeElement).toBe(map);
    expect(dispatch).not.toHaveBeenCalled();
  } finally { release(); }
});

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

it.each(keyboardPlacement)("only buffers $key after the keyboard cursor places text", ({ key, presses }) => {
  const dispatch = vi.fn();
  const meta = layers(undefined, { utility: "text", textAhead: true, keyboardCursor: { mode: "click", finish: "canvasCommitDraft", escape: "app" } });
  const view = render(<Host layersJson={meta} onDispatch={dispatch} />);
  const surface = view.container.firstElementChild as HTMLElement;
  const buffer = surface.querySelector<HTMLTextAreaElement>("[data-text-ahead]")!;
  surface.focus();
  fireEvent.keyDown(surface, { key }); fireEvent.keyUp(surface, { key });
  expect(document.activeElement).not.toBe(buffer);
  expect(dispatch.mock.calls.filter(([action]) => action === "up")).toHaveLength(0);
  fireEvent.keyDown(surface, { key: "ArrowRight" });
  fireEvent.keyDown(surface, { key }); fireEvent.keyUp(surface, { key });
  if (presses === 2) {
    expect(document.activeElement).not.toBe(buffer);
    fireEvent.keyDown(surface, { key }); fireEvent.keyUp(surface, { key });
  }
  using sqlite = new DatabaseSync(":memory:");
  const expected = sqlite.prepare("select count(*) as count from json_each(?) where json_extract(value, '$.key') = ? and json_extract(value, '$.presses') = ?").get(JSON.stringify(keyboardPlacement), key, presses) as { count: number };
  expect(dispatch.mock.calls.filter(([action]) => action === "up")).toHaveLength(expected.count);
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

it.each(["escape", "discard"] as const)("keeps refused type-ahead available to copy, then dismisses by %s", async (choice) => {
  const onDispatch=vi.fn(),writeText=vi.fn(async()=>{});
  Object.defineProperty(navigator,"clipboard",{configurable:true,value:{writeText}});
  const view=render(<Host layersJson={layers()} onDispatch={onDispatch} />);
  fireEvent.pointerUp(view.container.querySelector("canvas")!,{button:0});
  const buffer=view.container.querySelector<HTMLTextAreaElement>("[data-text-ahead]")!;
  fireEvent.input(buffer,{target:{value:handoff.typed}});
  view.rerender(<Host layersJson={layers({...corpus.overlay,limit:handoff.limit})} onDispatch={onDispatch} />);
  const editor=view.container.querySelector<HTMLTextAreaElement>("[data-canvas-text-overlay]")!;
  using sqlite=new DatabaseSync(":memory:");
  const independent=sqlite.prepare("select length(cast(? as blob)) > ? as rejected").get(handoff.typed,handoff.limit) as {rejected:number};
  expect(Boolean(independent.rejected)).toBe(true);expect(editor.value).toBe(corpus.overlay.value);
  expect(buffer.value).toBe(handoff.typed);expect(buffer.closest<HTMLElement>("[data-text-ahead-frame]")?.style.visibility).toBe("visible");
  expect(view.container.querySelector('[role="alert"]')?.textContent).toBe(handoff.notice);
  const copy=[...view.container.querySelectorAll("button")].find(button=>button.textContent==="copy")!;
  fireEvent.pointerDown(copy,{button:0});copy.focus();await act(async () => void fireEvent.click(copy));expect(writeText).toHaveBeenCalledWith(handoff.typed);
  expect(view.container.querySelector("[data-canvas-text-overlay]")).toBe(editor);
  expect(onDispatch.mock.calls).toEqual([["textEditInput",{id:"a",value:corpus.overlay.value,refused:true}]]);
  if(choice === "escape") fireEvent.keyDown(copy,{key:"Escape"});
  else { const discard=[...view.container.querySelectorAll("button")].find(button=>button.textContent==="discard")!;fireEvent.pointerDown(discard,{button:0});discard.focus();fireEvent.click(discard); }
  expect(buffer.value).toBe("");
  expect(buffer.closest<HTMLElement>("[data-text-ahead-frame]")?.style.visibility).toBe("hidden");
  expect(document.activeElement).toBe(editor);
});

it.each(lateFocus.cases)("respects late editor ownership: $name", ({leave,typed,returnToDraft}) => {
  const onDispatch=vi.fn();
  const tree=(edit?:unknown) => <><Host layersJson={layers(edit)} onDispatch={onDispatch} /><button>{lateFocus.outside}</button></>;
  const view=render(tree());fireEvent.pointerUp(view.container.querySelector("canvas")!,{button:0});
  const buffer=view.container.querySelector<HTMLTextAreaElement>("[data-text-ahead]")!;
  if(typed)fireEvent.input(buffer,{target:{value:lateFocus.typed}});
  const outside=[...view.container.querySelectorAll("button")].find(button=>button.textContent===lateFocus.outside)!;
  if(leave === "pointer")fireEvent.pointerDown(outside,{button:0});outside.focus();
  if(returnToDraft === "focus")buffer.focus();
  if(returnToDraft === "retry")fireEvent.click(view.getByRole("button",{name:"retry"}));
  view.rerender(tree(corpus.overlay));
  const editor=view.container.querySelector<HTMLTextAreaElement>("[data-canvas-text-overlay]")!;
  if(returnToDraft === "retry") {
    expect(document.activeElement).toBe(editor);expect(buffer.value).toBe("");expect(editor.value).toBe(lateFocus.typed);
    expect(onDispatch.mock.calls).toEqual([["textEditInput",{id:"a",value:lateFocus.typed}]]);
  } else {
    expect(document.activeElement).toBe(returnToDraft === "focus" ? buffer : outside);expect(buffer.value).toBe(typed ? lateFocus.typed : "");
    expect(buffer.closest<HTMLElement>("[data-text-ahead-frame]")?.style.visibility).toBe(typed ? "visible" : "hidden");
    if(typed)expect(view.container.querySelector('[role="alert"]')?.textContent).toBe("late");
    expect(editor.value).toBe(corpus.overlay.value);expect(onDispatch).not.toHaveBeenCalled();
    using sqlite=new DatabaseSync(":memory:");const expected=sqlite.prepare("select case when ? then ? else '' end as value").get(Number(typed),lateFocus.typed) as {value:string};
    expect(buffer.value).toBe(expected.value);
  }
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
    await act(async () => void fireEvent.click(copy!));
    expect(view.getByRole("status").textContent).toBe(clipboardDraft.copied);
    expect(writeText).toHaveBeenCalledWith("kept text");
    writeText.mockRejectedValueOnce(new DOMException("denied", "NotAllowedError"));
    await act(async () => void fireEvent.click(copy!));
    expect(view.getByRole("status").textContent).toBe(clipboardDraft.failed);
    expect(buffer.value).toBe("kept text");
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

it("retires queued clipboard work when the draft is discarded", async () => {
  vi.useFakeTimers();
  const started = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  const writeText = vi.fn(async (text: string) => {
    if (text === clipboardDraft.held) { started.resolve(); await finish.promise; }
  });
  const clipboard = Object.getOwnPropertyDescriptor(navigator, "clipboard");
  Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText } });
  const held = writeSystemClipboardText({ dslText: clipboardDraft.held });
  try {
    await started.promise;
    const view = render(<Host layersJson={layers()} onDispatch={vi.fn()} />);
    fireEvent.pointerUp(view.container.querySelector("canvas")!, { button: 0 });
    const buffer = view.container.querySelector<HTMLTextAreaElement>("[data-text-ahead]")!;
    fireEvent.input(buffer, { target: { value: clipboardDraft.draft } });
    act(() => void vi.advanceTimersByTime(CANVAS_TYPE_AHEAD_MILLISECONDS));
    fireEvent.click(view.getByRole("button", { name: labels.copy }));
    fireEvent.keyDown(buffer, { key: "Escape" });
    finish.resolve();
    await held;
    await writeSystemClipboardText({ dslText: clipboardDraft.next });
    expect(writeText.mock.calls.flat()).toEqual([clipboardDraft.held, clipboardDraft.next]);
    expect(view.queryByRole("status")).toBeNull();
  } finally {
    finish.resolve();
    await held;
    if (clipboard) Object.defineProperty(navigator, "clipboard", clipboard);
    else Reflect.deleteProperty(navigator, "clipboard");
    vi.useRealTimers();
  }
});

it("leaves Escape to an active input method when its key event omits composition state", () => {
  const view=render(<Host layersJson={layers()} onDispatch={vi.fn()} />);
  fireEvent.pointerUp(view.container.querySelector("canvas")!,{button:0});
  const buffer=view.container.querySelector<HTMLTextAreaElement>("[data-text-ahead]")!;
  fireEvent.compositionStart(buffer);
  fireEvent.input(buffer,{target:{value:imeKeys.provisional},isComposing:false});
  fireEvent.keyDown(buffer,{key:"Escape",isComposing:false});
  using sqlite=new DatabaseSync(":memory:");
  const expected=sqlite.prepare("select ? as value").get(imeKeys.provisional) as {value:string};
  expect(document.activeElement).toBe(buffer);
  expect(buffer.value).toBe(expected.value);
  expect(buffer.closest<HTMLElement>("[data-text-ahead-frame]")!.style.visibility).toBe("visible");
  fireEvent.compositionEnd(buffer);
  fireEvent.keyDown(buffer,{key:"Escape",isComposing:false});
  expect(document.activeElement).not.toBe(buffer);
  expect(buffer.value).toBe(expected.value);
});

it.each(imeHandoff.cases)("preserves the composing input for $name", ({ interim, intermediate, committed, boundary, live, limit, expected }) => {
  const onDispatch = vi.fn();
  const view = render(<Host layersJson={layers()} onDispatch={onDispatch} />);
  const buffer = view.container.querySelector<HTMLTextAreaElement>("[data-text-ahead]")!;
  fireEvent.pointerUp(view.container.querySelector("canvas")!, { button: 0 });
  fireEvent.compositionStart(buffer);
  fireEvent.input(buffer, { target: { value: interim }, isComposing: true });
  view.rerender(<Host layersJson={layers({ ...corpus.overlay, live, ...(limit === null ? {} : { limit }) })} onDispatch={onDispatch} />);
  expect(document.activeElement).toBe(buffer);
  expect(buffer.value).toBe(interim);
  expect(onDispatch).not.toHaveBeenCalled();

  if (boundary === "continue") fireEvent.input(buffer, { target: { value: committed }, isComposing: false });
  fireEvent.compositionEnd(buffer);
  expect(document.activeElement).toBe(buffer);
  expect(onDispatch).not.toHaveBeenCalled();
  if (intermediate) {
    fireEvent.input(buffer, { target: { value: intermediate }, inputType: "insertCompositionText", isComposing: false });
    expect(document.activeElement).toBe(buffer);
    expect(onDispatch).not.toHaveBeenCalled();
  }
  if (boundary === "continue") fireEvent.click(view.getByRole("button", { name: labels.resume }));
  else {
    if (boundary === "withdrawn") view.rerender(<Host layersJson={layers()} onDispatch={onDispatch} />);
    if (boundary === "replacement") view.rerender(<Host layersJson={layers({ ...corpus.overlay, id: "replacement" })} onDispatch={onDispatch} />);
    fireEvent.input(buffer, { target: { value: committed }, isComposing: false });
  }

  if (expected === null) {
    expect(buffer.value).toBe(committed);
    const inputs = onDispatch.mock.calls.filter(([action]) => action === "textEditInput");
    if (boundary === "refused") expect(inputs).toEqual([["textEditInput", expect.objectContaining({ id: corpus.overlay.id, value: corpus.overlay.value, refused: true })]]);
    else expect(inputs).toHaveLength(0);
  } else {
    const editor = view.container.querySelector<HTMLTextAreaElement>("[data-canvas-text-overlay]")!;
    expect(document.activeElement).toBe(editor);
    expect(editor.value).toBe(expected);
    expect(buffer.value).toBe("");
    expect(onDispatch.mock.calls).toEqual([["textEditInput", expect.objectContaining({ id: corpus.overlay.id, value: expected })]]);
    if (live) expect(onDispatch.mock.calls[0]?.[1]).toMatchObject({ typing: corpus.overlay.id, selection: [expected.length, expected.length] });
  }
});
