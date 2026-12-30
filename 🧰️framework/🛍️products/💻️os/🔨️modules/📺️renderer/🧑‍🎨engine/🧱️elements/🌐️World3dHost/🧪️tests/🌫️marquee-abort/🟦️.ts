// @vitest-environment jsdom
import ownership from "../../../../🧪️tests/🎛️editor-controls/ownership.json";
import pointerCases from "../../../../🧪️tests/🎛️editor-controls/marquee-pointer.json";
import focusCases from "../../../../🧪️tests/🎛️editor-controls/surface-focus.json";
import { afterEach, describe, expect, it, vi } from "vitest";
import { swallowWorldMarqueeRelease, watchWorldMarqueeAbort } from "../../👆️pointer-and-drop/🔶️active-utility/🟦️.ts";

const disposers: (() => void)[] = [];
afterEach(() => {
  for (const dispose of disposers.splice(0)) dispose();
  document.body.replaceChildren();
});

const pointer = (type: string, pointerId = 7) => Object.assign(new MouseEvent(type, { bubbles: true }), { pointerId });

const mount = () => {
  const host = document.createElement("div");
  host.tabIndex = 0;
  const inside = document.createElement("button");
  const outside = document.createElement("button");
  host.append(inside);
  document.body.append(host, outside);
  const abort = vi.fn();
  disposers.push(watchWorldMarqueeAbort(host, 7, abort));
  return { host, inside, outside, abort };
};

describe("a marquee in flight ends without a trace on a window fact", () => {
  it.each(pointerCases)("isolates another contact's $other from the owner's $own", ({ other, own }) => {
    const { host, abort } = mount();
    host.dispatchEvent(pointer("lostpointercapture", 9));
    expect(abort).not.toHaveBeenCalled();
    host.dispatchEvent(pointer(other, 9));
    host.dispatchEvent(pointer("lostpointercapture"));
    expect(abort).toHaveBeenCalledTimes(1);
    const seen: number[] = [];
    for (const type of new Set([other, own])) host.addEventListener(type, event => seen.push((event as PointerEvent).pointerId));
    swallowWorldMarqueeRelease(window, 7);
    host.dispatchEvent(pointer(other, 9));
    host.dispatchEvent(pointer(own));
    host.dispatchEvent(pointer(own));
    expect(seen).toEqual([9, 7]);
  });

  it.each(pointerCases)("ends only on the owning frame and contact's $own after $other", ({ other, own }) => {
    const frame = document.createElement("iframe");
    document.body.append(frame);
    const host = frame.contentDocument!.body;
    const abort = vi.fn(), finish = vi.fn();
    disposers.push(watchWorldMarqueeAbort(host, 7, abort, finish));
    window.dispatchEvent(pointer(own));
    host.dispatchEvent(pointer(other, 9));
    expect(abort).not.toHaveBeenCalled();
    expect(finish).not.toHaveBeenCalled();
    host.dispatchEvent(pointer(own));
    host.dispatchEvent(pointer("lostpointercapture"));
    frame.contentWindow!.dispatchEvent(new Event("blur"));
    expect(abort).toHaveBeenCalledTimes(Number(own === "pointercancel"));
    expect(finish).toHaveBeenCalledTimes(Number(own === "pointerup"));
  });

  it.each(focusCases)("resolves $target inside the host document", ({ target, cancel }) => {
    const frame = document.createElement("iframe");
    document.body.append(frame);
    const doc = frame.contentDocument!;
    const host = doc.createElement("div"), inside = doc.createElement("button"), sibling = doc.createElement("button");
    host.append(inside);
    doc.body.append(host, sibling);
    const abort = vi.fn();
    disposers.push(watchWorldMarqueeAbort(host, 7, abort));
    host.dispatchEvent(new FocusEvent("focusout", { relatedTarget: target === "none" ? null : target === "inside" ? inside : sibling }));
    expect(abort).toHaveBeenCalledTimes(Number(cancel));
    window.dispatchEvent(new Event("blur"));
    expect(abort).toHaveBeenCalledTimes(Number(cancel));
    doc.defaultView!.dispatchEvent(new Event("blur"));
    expect(abort).toHaveBeenCalledTimes(1);
  });

  it.each(ownership)("routes Escape from $target with $active active", row => {
    const calls: string[] = [];
    const targets = new Map<string, EventTarget>([["window", window]]);
    for (const id of ["left", "right"]) {
      const pane = document.createElement("section");
      pane.dataset.slot = "window";
      pane.dataset.active = String(row.active === id);
      pane.innerHTML = '<div tabindex="0"></div><input><aside role="dialog"><button></button></aside>';
      document.body.append(pane);
      const host = pane.querySelector("div")!;
      targets.set(id, host);
      if (id === "left") {
        targets.set("field", pane.querySelector("input")!);
        targets.set("dialog", pane.querySelector("button")!);
      }
      disposers.push(watchWorldMarqueeAbort(host, 7, () => calls.push(id)));
    }
    const event = new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true, isComposing: row.composing });
    if (row.handled) event.preventDefault();
    targets.get(row.target)!.dispatchEvent(event);
    expect(calls).toEqual(row.aborts);
  });

  it("aborts when focus leaves the host and not when it moves inside it", () => {
    const { host, inside, outside, abort } = mount();
    host.dispatchEvent(new FocusEvent("focusout", { relatedTarget: inside }));
    expect(abort).not.toHaveBeenCalled();
    host.dispatchEvent(new FocusEvent("focusout", { relatedTarget: outside }));
    expect(abort).toHaveBeenCalledTimes(1);
    host.dispatchEvent(new FocusEvent("focusout", { relatedTarget: null }));
    expect(abort).toHaveBeenCalledTimes(1);
  });

  it("aborts when the pointer capture is taken away before any release, not after one", () => {
    const { host, abort } = mount();
    window.dispatchEvent(pointer("pointerup"));
    host.dispatchEvent(pointer("lostpointercapture"));
    expect(abort).not.toHaveBeenCalled();
    disposers.pop()!();
    const lost = mount();
    lost.host.dispatchEvent(pointer("lostpointercapture"));
    expect(lost.abort).toHaveBeenCalledTimes(1);
  });

  it("ignores the capture an element inside the host loses, as a finger does when the host takes it over", () => {
    const { host, inside, abort } = mount();
    inside.dispatchEvent(pointer("lostpointercapture"));
    expect(abort).not.toHaveBeenCalled();
    host.dispatchEvent(pointer("lostpointercapture"));
    expect(abort).toHaveBeenCalledTimes(1);
  });

  it("leaves the swallowed release visible to window listeners, which count the fingers", () => {
    const seen: string[] = [];
    const count = (event: Event) => void seen.push(event.type);
    window.addEventListener("pointerup", count, true);
    disposers.push(() => window.removeEventListener("pointerup", count, true));
    swallowWorldMarqueeRelease(window, 7);
    document.body.dispatchEvent(pointer("pointerup"));
    expect(seen).toEqual(["pointerup"]);
  });

  it("aborts on the window blur and on Escape, once", () => {
    const blur = mount();
    window.dispatchEvent(new Event("blur"));
    window.dispatchEvent(new Event("blur"));
    expect(blur.abort).toHaveBeenCalledTimes(1);
    const escape = mount();
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "a" }));
    expect(escape.abort).not.toHaveBeenCalled();
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
    expect(escape.abort).toHaveBeenCalledTimes(1);
  });

  it("stops watching once the marquee ended on its own", () => {
    const { host, abort } = mount();
    disposers.pop()!();
    host.dispatchEvent(new FocusEvent("focusout", { relatedTarget: null }));
    window.dispatchEvent(new Event("blur"));
    expect(abort).not.toHaveBeenCalled();
  });

  it("swallows exactly the one release that follows and lets the next press through", () => {
    const seen: string[] = [];
    const record = (event: Event) => seen.push(event.type);
    for (const type of ["pointerup", "pointerdown"]) document.addEventListener(type, record);
    swallowWorldMarqueeRelease(window, 7);
    document.body.dispatchEvent(pointer("pointerup"));
    document.body.dispatchEvent(pointer("pointerup"));
    swallowWorldMarqueeRelease(window, 7);
    document.body.dispatchEvent(pointer("pointerdown"));
    document.body.dispatchEvent(pointer("pointerup"));
    expect(seen).toEqual(["pointerup", "pointerdown", "pointerup"]);
    for (const type of ["pointerup", "pointerdown"]) document.removeEventListener(type, record);
  });
});
