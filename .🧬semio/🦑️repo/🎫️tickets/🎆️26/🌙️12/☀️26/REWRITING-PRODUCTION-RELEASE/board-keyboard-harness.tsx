import { JSDOM } from "jsdom";
import assert from "node:assert/strict";
const dom = new JSDOM("<!doctype html><body></body>", { url: "http://localhost" });
for (const key of ["window","document","navigator","Node","Element","HTMLElement","HTMLCanvasElement","KeyboardEvent","Event","MutationObserver"]) Object.defineProperty(globalThis, key, { configurable: true, value: (dom.window as any)[key] });
(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
const React = await import("react");
const { render, fireEvent, cleanup } = await import("@testing-library/react");
const { useBoardPointerAndKeyboard } = await import(process.cwd() + "/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/👆️board-pointer-and-keyboard/🟦️.ts");
let changed = false, cycles = 0, cancels = 0, renders = 0, flushes = 0, settles = 0, buffered = 0;
const session = { brushCycleCandidate: (_forward: boolean) => { cycles++; return changed; }, cancelAreaSelect: () => { cancels++; return changed; }, renderFrame: () => { renders++; } };
const canvas = document.createElement("canvas"), pane = document.createElement("section"), field = document.createElement("input");
pane.dataset.slot = "window"; pane.dataset.active = "true"; pane.append(canvas, field); document.body.append(pane);
const ref = (current: any) => ({ current });
const core: any = { canvasRef: ref(canvas), containerRef: ref(null), sessionRef: ref(session), hoverActiveRef: ref(true), suggestionMenuOwnsThisWindowRef: ref(false), scene: { interactive: true, activeUtility: "brush" }, sceneRef: ref(null), node: { controllerId: "c", surfaceId: "s" }, peerRef: ref(null), peerScope: { peers: new Map(), gestures: new Map() }, flushBoardEvents: () => { flushes++; }, settleGestureEnd: () => { settles++; return []; }, dispatchBufferedEvents: () => { buffered++; }, readContainerSize: () => ({ w: 1, h: 1 }) };
function Harness() { useBoardPointerAndKeyboard(core); return null; }
render(React.createElement(Harness));
function key(target: Element, options: KeyboardEventInit) { const e = new window.KeyboardEvent("keydown", { bubbles: true, cancelable: true, ...options }); target.dispatchEvent(e); return e; }
let e = key(canvas, { key: "Tab" }); assert.equal(e.defaultPrevented, false); assert.equal(cycles, 1); assert.equal(flushes, 0);
changed = true; e = key(canvas, { key: "Tab" }); assert.equal(e.defaultPrevented, true); assert.equal(cycles, 2); assert.equal(flushes, 1); assert.equal(renders, 1);
e = key(field, { key: "Tab" }); assert.equal(e.defaultPrevented, false); assert.equal(cycles, 2);
e = key(canvas, { key: "Tab", ctrlKey: true }); assert.equal(e.defaultPrevented, false); assert.equal(cycles, 2);
e = key(canvas, { key: "Tab", isComposing: true }); assert.equal(e.defaultPrevented, false); assert.equal(cycles, 2);
const foreign = document.createElement("div"); foreign.dataset.slot = "window"; document.body.append(foreign); e = key(foreign, { key: "Escape" }); assert.equal(cancels, 0); assert.equal(e.defaultPrevented, false);
e = key(canvas, { key: "Escape" }); assert.equal(e.defaultPrevented, true); assert.equal(cancels, 1); assert.equal(settles, 1); assert.equal(buffered, 1);
cleanup(); dom.window.close(); console.log("PASS mounted Board keyboard: no-op and ownership pass-through, changed Tab flush, Escape gesture cleanup");
