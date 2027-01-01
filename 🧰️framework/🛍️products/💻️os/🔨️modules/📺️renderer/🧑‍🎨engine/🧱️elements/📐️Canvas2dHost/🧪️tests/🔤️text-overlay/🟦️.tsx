/** 🔤️ The DOM text overlay follows the published edit: it reports typing once composed, keeps its own value across echoes and ends each session once. */
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import opentype from "opentype.js";
import Ajv from "ajv";
import lineGoalSchema from "../🧫️fixtures/📝️text/line-goal.schema.json" with { type: "json" };
import { bisectRight, extent, leastIndex } from "d3-array";
import largeBounds from "../🧫️fixtures/📝️text/large-overlay-bounds.json" with { type: "json" };
import { DatabaseSync } from "node:sqlite";
import emptyFirstLine from "../🧫️fixtures/📝️text/empty-first-line.json" with { type: "json" };
import delayedLineLayout from "../🧫️fixtures/📝️text/delayed-line-layout.json" with { type: "json" };
import curvedTouch from "../🧫️fixtures/📝️text/curved-touch.json" with { type: "json" };
import imeKeys from "../🧫️fixtures/📝️text/ime-keys.json" with { type: "json" };
import lineGoal from "../🧫️fixtures/📝️text/line-goal.json" with { type: "json" };
import curvedWordHit from "../🧫️fixtures/📝️text/word-curved-hit.json" with { type: "json" };
import wordHit from "../🧫️fixtures/📝️text/word-hit.json" with { type: "json" };
import wordHitSchema from "../🧫️fixtures/📝️text/word-hit.schema.json" with { type: "json" };
import modifiedLineGoal from "../🧫️fixtures/📝️text/modified-line-goal.json" with { type: "json" };
import modifiedLineGoalSchema from "../🧫️fixtures/📝️text/modified-line-goal.schema.json" with { type: "json" };
import { afterEach, expect, it, vi } from "vitest";
import corpus from "../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/🔤️text-overlay/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import { Canvas2dTextOverlay, parseCanvas2dTextOverlay } from "../../🔤️text-overlay/🟦️.tsx";
import { canvas2dLayerRecords, parseTextOverlay, rememberCanvas2dLayerChunks } from "@semio-tech/framework";
import admission from "../🧫️fixtures/📝️text/overlay-admission.json" with { type: "json" };

afterEach(cleanup);

it("admits a retained text overlay once across distinct canvas pictures", () => {
  const chunks = new Map([
    ["utility", JSON.stringify([{ role: "meta", utility: "select" }])],
    ["selection", JSON.stringify([{ role: "meta", selection: ["shape"] }])],
  ]);
  const reads = new Map<string, number>();
  const costs = new Map<string, number>();
  for (const [id, value] of Object.entries({
    draft: { ...corpus.overlay, id: "draft" },
    edited: { ...corpus.overlay, id: "edited", revision: 1 },
    invalid: { ...corpus.overlay, id: "invalid", transform: [] },
  })) {
    const chunk = JSON.stringify([{ role: "meta", textEdit: value }]);
    chunks.set(id, chunk);
    const picture = "canvas2d:picture:overlay-probe-" + id;
    rememberCanvas2dLayerChunks(picture, [chunk]);
    const record = canvas2dLayerRecords(picture)[0]!.textEdit as typeof value;
    const input = record.actions.input;
    Object.defineProperty(record.actions, "input", { enumerable: true, get() {
      reads.set(id, (reads.get(id) ?? 0) + 1);
      return input;
    }});
    parseTextOverlay(record);
    expect(reads.get(id)).toBeGreaterThan(0);
    costs.set(id, reads.get(id)!);
    reads.delete(id);
  }

  for (const row of admission.pictures) {
    const picture = "canvas2d:picture:overlay-fixture-" + row.picture;
    rememberCanvas2dLayerChunks(picture, row.chunks.map(id => chunks.get(id)!));
    expect(parseCanvas2dTextOverlay(picture)?.id ?? null).toBe(row.expected);
    const expected = Object.entries(row.validations).map(([id, count]) => [id, (count ?? 0) * costs.get(id)!] as const);
    expect(Object.fromEntries(reads), row.picture).toEqual(Object.fromEntries(expected));
  }
});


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
      <Canvas2dTextOverlay published={parseCanvas2dTextOverlay(layers(value))} camera={{ x: 0, y: 0, zoom: 2 }} viewportWidth={800} viewportHeight={600} surface={surface} onDispatch={onDispatch} />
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

it.each(imeKeys.cases)("leaves $key to an active input method when the key event omits composition state", ({key,ctrlKey}) => {
  const { field, onDispatch } = mount(corpus.overlay);
  const textarea=field()!;fireEvent.compositionStart(textarea);
  fireEvent.keyDown(textarea,{key,ctrlKey,isComposing:false});
  expect(field()).toBe(textarea);expect(onDispatch).not.toHaveBeenCalled();
  fireEvent.compositionEnd(textarea);fireEvent.keyDown(textarea,{key:"Escape"});
  using sqlite=new DatabaseSync(":memory:");
  const expected=sqlite.prepare("select ? as action").get(imeKeys.afterComposition) as {action:string};
  expect(onDispatch.mock.calls.map(([action])=>action)).toEqual([expected.action]);
});

it("keeps an over-limit provisional composition intact until it ends", () => {
  const { field,onDispatch }=mount({...corpus.overlay,limit:6}),textarea=field()!;
  fireEvent.compositionStart(textarea);fireEvent.input(textarea,{target:{value:imeKeys.provisional},isComposing:false});
  expect(textarea.value).toBe(imeKeys.provisional);expect(onDispatch).not.toHaveBeenCalled();
  fireEvent.compositionEnd(textarea);
  expect(textarea.value).toBe(corpus.overlay.value);
  expect(onDispatch.mock.calls).toEqual([["textEditInput",{id:"a",value:corpus.overlay.value,refused:true}]]);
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

it.each(["touch", "pen"] as const)("selects curved text by %s drag", (pointerType) => {
  const { field, onDispatch } = mount({ ...corpus.overlay, value: "abc", lines: corpus.curve.lines });
  const textarea = field()!, hit = textarea.parentElement!.querySelector<SVGGElement>("[data-text-hit]")!;
  const capture = vi.fn();Object.defineProperty(hit,"setPointerCapture",{value:capture,configurable:true});
  const send = (type:string, point:readonly number[], buttons:number) => {
    const event = new MouseEvent(type,{bubbles:true,cancelable:true,button:0,buttons,clientX:400+2*point[0]!,clientY:300+2*point[1]!});
    Object.defineProperties(event,{pointerType:{value:pointerType},pointerId:{value:curvedTouch.pointerId}});act(()=>hit.dispatchEvent(event));
  };
  const closest = (point:readonly number[]) => leastIndex(corpus.curve.lines[0]!.stops, stop => Math.hypot(stop.frame![0]!-point[0]!,stop.frame![1]!-point[1]!));
  send("pointerdown",curvedTouch.from,1);send("pointermove",curvedTouch.to,1);send("pointerup",curvedTouch.to,0);
  expect([textarea.selectionStart,textarea.selectionEnd]).toEqual(curvedTouch.selection);
  expect(curvedTouch.selection).toEqual([closest(curvedTouch.from),closest(curvedTouch.to)]);
  expect(capture).toHaveBeenCalledWith(curvedTouch.pointerId);expect(onDispatch).not.toHaveBeenCalled();
});

it("ignores a second pointer and stops selecting after pointer cancellation", () => {
  const { field } = mount({ ...corpus.overlay, value:"abc", lines:corpus.curve.lines });
  const textarea=field()!,hit=textarea.parentElement!.querySelector<SVGGElement>("[data-text-hit]")!;
  Object.defineProperty(hit,"setPointerCapture",{value:vi.fn(),configurable:true});
  const send = (type:string, id:number, point:readonly number[], buttons:number) => {
    const event=new MouseEvent(type,{bubbles:true,cancelable:true,button:0,buttons,clientX:400+2*point[0]!,clientY:300+2*point[1]!});
    Object.defineProperties(event,{pointerType:{value:"touch"},pointerId:{value:id}});act(()=>hit.dispatchEvent(event));return event.defaultPrevented;
  };
  expect(send("pointerdown",1,curvedTouch.from,1)).toBe(true);
  send("pointerdown",2,curvedTouch.to,1);send("pointermove",2,curvedTouch.to,1);
  expect([textarea.selectionStart,textarea.selectionEnd]).toEqual([1,1]);
  send("pointercancel",1,curvedTouch.from,0);send("pointermove",1,curvedTouch.to,1);
  expect([textarea.selectionStart,textarea.selectionEnd]).toEqual([1,1]);
  send("pointerdown",2,curvedTouch.to,1);send("pointerup",2,curvedTouch.to,0);
  expect([textarea.selectionStart,textarea.selectionEnd]).toEqual([3,3]);
});

it("hands the wheel to the canvas under it", () => {
  const onWheel = vi.fn((event: Event) => (event as WheelEvent).deltaY);
  const surface = { current: null as HTMLElement | null };
  const view = render(
    <div ref={(node) => { surface.current = node; }}>
      <canvas />
      <Canvas2dTextOverlay published={parseCanvas2dTextOverlay(layers(corpus.overlay))} camera={{ x: 0, y: 0, zoom: 1 }} viewportWidth={800} viewportHeight={600} surface={surface} onDispatch={vi.fn()} />
    </div>,
  );
  view.container.querySelector("canvas")!.addEventListener("wheel", onWheel);
  fireEvent.wheel(view.container.querySelector("textarea")!, { deltaY: 40 });
  expect(onWheel).toHaveReturnedWith(40);
});

it("line movement cases satisfy their neutral schema",()=>expect(new Ajv().validate(lineGoalSchema,lineGoal)).toBe(true));

it.each(lineGoal.cases)("resets remembered column after $key before vertical movement", ({key,start,goal}) => {
  const {field}=mount({...corpus.overlay,value:lineGoal.value,lines:lineGoal.lines});
  const textarea=field()!;textarea.setSelectionRange(start,start);fireEvent.select(textarea);
  fireEvent.keyDown(textarea,{key:"ArrowDown"});fireEvent.keyDown(textarea,{key});fireEvent.keyDown(textarea,{key:"ArrowDown"});
  const last=lineGoal.lines[2]!, nearest=leastIndex(last.stops,stop=>Math.abs(stop.x-goal));
  if (nearest === undefined) throw new Error("Missing caret stop");
  expect([textarea.selectionStart,textarea.selectionEnd]).toEqual([last.stops[nearest]!.offset,last.stops[nearest]!.offset]);
});

it("modified navigation cases satisfy their neutral schema",()=>expect(new Ajv().validate(modifiedLineGoalSchema,modifiedLineGoal)).toBe(true));
it.each(modifiedLineGoal)("forgets vertical goal after native $modifier $key", ({key,modifier,nativeOffset,goal}) => {
  const {field}=mount({...corpus.overlay,value:lineGoal.value,lines:lineGoal.lines});
  const textarea=field()!;textarea.setSelectionRange(3,3);fireEvent.select(textarea);fireEvent.keyDown(textarea,{key:"ArrowDown"});
  expect(fireEvent.keyDown(textarea,{key,[modifier]:true})).toBe(true);
  textarea.setSelectionRange(nativeOffset,nativeOffset);fireEvent.select(textarea);
  fireEvent.keyDown(textarea,{key:"ArrowDown"});
  const last=lineGoal.lines[2]!, nearest=leastIndex(last.stops,stop=>Math.abs(stop.x-goal));
  if (nearest === undefined) throw new Error("Missing caret stop");
  expect([textarea.selectionStart,textarea.selectionEnd]).toEqual([last.stops[nearest]!.offset,last.stops[nearest]!.offset]);
});

it("word hit cases satisfy their neutral schema",()=>expect(new Ajv().validate(wordHitSchema,wordHit)).toBe(true));
it.each(wordHit)("selects the word under the right half of a glyph on line $line", ({line,x,y}) => {
  const {field}=mount({...corpus.overlay,value:lineGoal.value,lines:lineGoal.lines});const textarea=field()!;
  fireEvent.mouseDown(textarea,{button:0,detail:2,clientX:400+2*x,clientY:300+2*y});
  const stops=lineGoal.lines[line]!.stops, index=bisectRight(stops.map(stop=>stop.x),x)-1, offset=stops[index]!.offset;
  const word=[...new Intl.Segmenter("en",{granularity:"word"}).segment(lineGoal.value)].find(part=>part.index<=offset&&offset<part.index+part.segment.length)!;
  expect([textarea.selectionStart,textarea.selectionEnd]).toEqual([word.index,word.index+word.segment.length]);
});

it("single press still uses the nearest caret stop",()=>{
 const {field}=mount({...corpus.overlay,value:lineGoal.value,lines:lineGoal.lines});const textarea=field()!,row=wordHit[0]!;
 fireEvent.mouseDown(textarea,{button:0,detail:1,clientX:400+2*row.x,clientY:300+2*row.y});
 const stops=lineGoal.lines[row.line]!.stops, nearest=leastIndex(stops,stop=>Math.abs(stop.x-row.x));
 if (nearest === undefined) throw new Error("Missing caret stop");
 expect([textarea.selectionStart,textarea.selectionEnd]).toEqual([stops[nearest]!.offset,stops[nearest]!.offset]);
});
it("double press uses the touched cluster on a curved text baseline",()=>{
 expect(new Ajv().validate(wordHitSchema,curvedWordHit)).toBe(true);
 const {field}=mount({...corpus.overlay,value:"abc",lines:corpus.curve.lines}),textarea=field()!,row=curvedWordHit[0]!;
 const hit=textarea.parentElement!.querySelector("[data-text-hit]")!;
 fireEvent.mouseDown(hit,{button:0,detail:2,clientX:400+2*row.x,clientY:300+2*row.y});
 const word=[...new Intl.Segmenter("en",{granularity:"word"}).segment("abc")][0]!;
 expect([textarea.selectionStart,textarea.selectionEnd]).toEqual([word.index,word.index+word.segment.length]);
});

it("a triple press on the empty first paragraph keeps its newline", () => {
  using sqlite = new DatabaseSync(":memory:");
  const { end } = sqlite.prepare("select instr(?, char(10)) - 1 as end").get(emptyFirstLine.value) as { end: number };
  expect(emptyFirstLine.selection).toEqual([0, end]);
  const { field } = mount({ ...corpus.overlay, value: emptyFirstLine.value, lines: emptyFirstLine.lines });
  const textarea = field()!;
  fireEvent.mouseDown(textarea, { button: 0, detail: 3, clientX: 400, clientY: 302 });
  expect([textarea.selectionStart, textarea.selectionEnd]).toEqual(emptyFirstLine.selection);
});

it.each(delayedLineLayout.cases)("leaves $key to the native field until the published geometry describes the typed value", ({ key, caret, expected, shiftKey }) => {
  const {before,after}=delayedLineLayout;
  const linesFor=(value:string)=>{
    let offset=0;
    return value.split("\n").map((line,index)=>{
      const stops=Array.from({length:line.length+1},(_,at)=>({offset:offset+at,x:at*10}));
      offset+=line.length+1;
      return {top:index*20,height:20,stops};
    });
  };
  using sqlite=new DatabaseSync(":memory:");
  const oracle=sqlite.prepare(`select case when ? = 'Home'
    then instr(?, char(10)) else length(?) end as offset`).get(key,after,after) as {offset:number};
  expect(oracle.offset).toBe(expected);
  expect(before.length).toBe(after.length);
  const overlay={...corpus.overlay,value:before,lines:linesFor(before)};
  const {field,publish}=mount(overlay);
  const textarea=field()!;
  fireEvent.input(textarea,{target:{value:after}});
  textarea.setSelectionRange(caret,caret);
  expect(fireEvent.keyDown(textarea,{key,shiftKey})).toBe(true);
  expect([textarea.selectionStart,textarea.selectionEnd]).toEqual([caret,caret]);
  publish({...overlay,value:after,lines:linesFor(after)});
  textarea.setSelectionRange(caret,caret);
  expect(fireEvent.keyDown(textarea,{key,shiftKey})).toBe(false);
  expect([textarea.selectionStart,textarea.selectionEnd]).toEqual([expected,shiftKey?caret:expected]);
});

it.each(largeBounds)("keeps $stopsCount published caret stops usable", ({stopsCount,left,right,width}) => {
  const stops=Array.from({length:stopsCount},(_,offset)=>({offset,x:offset%2 ? offset : -offset}));
  expect(extent(stops,stop=>stop.x)).toEqual([left,right]);
  const {field}=mount({...corpus.overlay,live:true,value:"a".repeat(stopsCount-1),lines:[{top:0,height:20,stops}]});
  expect(field()!.style.width).toBe(`${width}px`);
});
