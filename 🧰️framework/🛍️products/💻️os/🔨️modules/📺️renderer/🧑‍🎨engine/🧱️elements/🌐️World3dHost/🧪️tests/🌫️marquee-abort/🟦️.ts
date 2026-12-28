// @vitest-environment jsdom
import ownership from "../../../../🧪️tests/🎛️editor-controls/ownership.json";
import { afterEach, describe, expect, it, vi } from "vitest";
import { swallowWorldMarqueeRelease, watchWorldMarqueeAbort } from "../../👆️pointer-and-drop/🔶️active-utility/🟦️.ts";

const disposers: (() => void)[] = [];
afterEach(() => {
  for (const dispose of disposers.splice(0)) dispose();
  document.body.replaceChildren();
});

const mount = () => {
  const host = document.createElement("div");
  host.tabIndex = 0;
  const inside = document.createElement("button");
  const outside = document.createElement("button");
  host.append(inside);
  document.body.append(host, outside);
  const abort = vi.fn();
  disposers.push(watchWorldMarqueeAbort(host, abort));
  return { host, inside, outside, abort };
};

describe("a marquee in flight ends without a trace on a window fact", () => {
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
      disposers.push(watchWorldMarqueeAbort(host, () => calls.push(id)));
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
    window.dispatchEvent(new Event("pointerup"));
    host.dispatchEvent(new Event("lostpointercapture"));
    expect(abort).not.toHaveBeenCalled();
    disposers.pop()!();
    const lost = mount();
    lost.host.dispatchEvent(new Event("lostpointercapture"));
    expect(lost.abort).toHaveBeenCalledTimes(1);
  });

  it("ignores the capture an element inside the host loses, as a finger does when the host takes it over", () => {
    const { host, inside, abort } = mount();
    inside.dispatchEvent(new Event("lostpointercapture", { bubbles: true }));
    expect(abort).not.toHaveBeenCalled();
    host.dispatchEvent(new Event("lostpointercapture", { bubbles: true }));
    expect(abort).toHaveBeenCalledTimes(1);
  });

  it("leaves the swallowed release visible to window listeners, which count the fingers", () => {
    const seen: string[] = [];
    const count = (event: Event) => void seen.push(event.type);
    window.addEventListener("pointerup", count, true);
    disposers.push(() => window.removeEventListener("pointerup", count, true));
    swallowWorldMarqueeRelease();
    document.body.dispatchEvent(new Event("pointerup", { bubbles: true }));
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
    swallowWorldMarqueeRelease();
    document.body.dispatchEvent(new Event("pointerup", { bubbles: true }));
    document.body.dispatchEvent(new Event("pointerup", { bubbles: true }));
    swallowWorldMarqueeRelease();
    document.body.dispatchEvent(new Event("pointerdown", { bubbles: true }));
    document.body.dispatchEvent(new Event("pointerup", { bubbles: true }));
    expect(seen).toEqual(["pointerup", "pointerdown", "pointerup"]);
    for (const type of ["pointerup", "pointerdown"]) document.removeEventListener(type, record);
  });
});
