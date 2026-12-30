import test from "node:test";
import assert from "node:assert/strict";
import { JSDOM } from "jsdom";
import { editorOwnsEscape, editorTargetWindowId, editorWindowOwnsEvent } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts";
import { registerGestureProbeV1, windowGestureRunningV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️gesture-keys/🟦️.ts";
import { resolveUtilityChordV1, routeAppKeybindingV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⌨️window-scope/🟦️.ts";
import { canvasFitKeyScopeV1, canvasSpaceHeldV1, trackCanvasSpaceV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧭️navigation/🟦️.ts";
import { canvasInteractionV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧾️meta/🟦️.ts";
import { nextCanvasInputOrderV1, noteCanvasReleaseV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧰️tool-choice/🟦️.ts";
import { noteAuthorUtilityV1, utilityAnswerIsOvertakenV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️requested-utility/🙋️author-choice/🟦️.ts";
import fixture from "./editor-input-window-fixture.json" with { type: "json" };

function editorDom(markup: string) {
  const { window } = new JSDOM(markup);
  const globals = { window, Element: window.Element, HTMLElement: window.HTMLElement };
  const previous = Object.keys(globals).map(name => [name, Object.getOwnPropertyDescriptor(globalThis, name)] as const);
  for (const [name, value] of Object.entries(globals)) Object.defineProperty(globalThis, name, { configurable: true, value });
  return { window, close() {
    for (const [name, descriptor] of previous) if (descriptor) Object.defineProperty(globalThis, name, descriptor); else Reflect.deleteProperty(globalThis, name);
    window.close();
  } };
}

test("the event's own window outranks the active window", () => {
  for (const row of fixture.windowRouting) {
    const { window, close } = editorDom(`<div data-slot="window" id="left"><canvas id="leftEditor"></canvas></div>
      <div data-slot="window" id="right"><canvas id="rightEditor"></canvas><input id="rightInput"></div>`);
    const { document } = window;
    if (row.active) document.getElementById(row.active).setAttribute("data-active", "true");
    const target = row.origin ? document.getElementById(`${row.origin}Input`) : window;
    const event = new window.KeyboardEvent("keydown", { key: "Escape", bubbles: true });
    let owned;
    target.addEventListener("keydown", e => {
      owned = ["left", "right"].filter(id => editorWindowOwnsEvent(document.getElementById(`${id}Editor`), e));
    }, { once: true });
    target.dispatchEvent(event);
    close();
    assert.deepEqual(owned, row.owned);
  }
});

test("Escape reaches a surface after text, widgets and consumed keys", () => {
  const { window, close } = editorDom(`<div data-slot="window" data-active="true">
     <canvas id="canvas"></canvas><button id="button"></button><input id="input">
     <div contenteditable="true"><span id="editable"></span></div>
     <div role="dialog"><button id="dialog"></button></div>
     <button id="expanded" aria-expanded="true"></button>
   </div>`);
  const { document } = window;
  const canvas = document.getElementById("canvas");
  const actual = [];
  for (const row of fixture.escape) {
    const init = { key: "Escape", cancelable: true, ...(row.option ? { [row.option]: true } : {}) };
    const event = new window.KeyboardEvent("keydown", init);
    if (row.option === "defaultPrevented") event.preventDefault();
    const target = document.getElementById(row.target);
    target.addEventListener("keydown", e => actual.push(editorOwnsEscape(canvas, e)), { once: true });
    target.dispatchEvent(event);
  }
  close();
  assert.deepEqual(actual, fixture.escape.map(row => row.owned));
});

test("the receiving frame cannot borrow a sibling gesture, utility, or action", () => {
  const { window, close } = editorDom(`<div data-slot="window" id="plan" data-active="true"><button id="planBody"></button><button id="surface" data-surface-window-id="review"></button></div>
    <div data-slot="window" id="review"><button id="reviewBody"></button></div>
    <div data-window-focus-boundary data-id="review"><button id="reviewChrome"></button></div>`);
  const kinds = [{ id: "plan", actionIds: [], utilities: [] }, { id: "review", actionIds: ["nextPage"], utilities: ["preview"] }];
  const mounted = kinds.map(kind => ({ id: kind.id, windowKindId: kind.id }));
  const release = registerGestureProbeV1("review", () => ({ running: true, cycle: false }));
  try {
    for (const row of fixture.shortcutOwnership) {
      const target = window.document.getElementById(row.origin);
      const addressedWindowId = editorTargetWindowId(target);
      assert.equal(windowGestureRunningV1(addressedWindowId), row.running);
      assert.equal(resolveUtilityChordV1(kinds, mounted, addressedWindowId, "preview", () => row.armed).kind, row.utility);
      const result = routeAppKeybindingV1({ kinds, mounted, focusedWindowId: addressedWindowId, actionId: "nextPage", isCommand: false, editableFocused: false });
      assert.equal(result.kind, row.action);
    }
  } finally {
    release();
    close();
  }
});

test("Space and fit chords reach only the addressed canvas and leave native controls alone", () => {
  for (const row of fixture.canvasNavigation) {
    const markup = ["left", "right"].map(id => `<div data-slot="window" data-active="${id === row.active}"><div id="${id}"><canvas></canvas><input><button></button></div></div>`).join("");
    const { window, close } = editorDom(markup);
    const { document } = window;
    const hosts = [...document.querySelectorAll<HTMLElement>("[id]")];
    const release = hosts.map(host => trackCanvasSpaceV1(() => host));
    const target = row.target === "body" ? document.body : document.querySelector(row.target === "field" ? "input" : row.target === "button" ? "button" : `#${row.target} canvas`)!;
    const send = (key: string, code: string, shiftKey = false) => {
      const event = new window.KeyboardEvent("keydown", { key, code, shiftKey, bubbles: true, cancelable: true, isComposing: row.composing });
      if (row.handled) event.preventDefault();
      target.dispatchEvent(event);
      return event;
    };
    try {
      send(" ", "Space");
      const fit = send(row.scope === "all" ? "!" : "@", row.scope === "all" ? "Digit1" : "Digit2", true);
      for (const host of hosts) {
        assert.equal(canvasSpaceHeldV1(host.querySelector("canvas")), host.id === row.owner);
        assert.equal(canvasFitKeyScopeV1(fit, host), host.id === row.owner ? row.scope : null);
      }
      document.body.dispatchEvent(new window.KeyboardEvent("keyup", { key: " ", bubbles: true }));
      assert.equal(hosts.some(host => canvasSpaceHeldV1(host)), false);
    } finally {
      release.forEach(stop => stop());
      close();
    }
  }
});

test("canvas utilities come from shared picture metadata independently of the gesture flags", () => {
  for (const row of fixture.utilityMetadata) {
    const picture = JSON.stringify(row.layers);
    const { utility, running, cycle } = canvasInteractionV1(picture);
    assert.deepEqual({ utility: utility ?? null, running, cycle }, { utility: row.utility, running: row.running, cycle: row.cycle });
  }
});

test("the input ledger treats an earlier gesture release as stale in the chosen window and shell", () => {
  for (const row of fixture.utilityAnswerOrder) {
    const shell = {}, answerShell = row.sameShell ? shell : {};
    const earlyRelease = nextCanvasInputOrderV1();
    noteAuthorUtilityV1(shell, row.choiceOwner, 10);
    noteCanvasReleaseV1(answerShell, 11, row.beforeChoice ? earlyRelease : nextCanvasInputOrderV1());
    assert.equal(utilityAnswerIsOvertakenV1(answerShell, row.answerOwner, 11), row.overtaken);
  }
});

