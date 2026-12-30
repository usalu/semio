import { afterEach, expect, it, vi } from "vitest";
import { focusActiveSearchInput, queryWindowSearchInput, routeEngagementKey, routeWindowSearchEscape, routeWindowSearchKeydown, routeWindowSearchSpace } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🟦️.tsx";
import { routeModeWindowSearchKeydownV1 } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/🧭️mode-layout-state-and-sync/⌨️search-route.ts";
import { useModeLayoutState } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas/🧭️mode-layout-state-and-sync/🟦️.tsx";

afterEach(() => { document.body.innerHTML = ""; });

it("routes a key only to its own active window among concurrent editors", () => {
  expect(typeof useModeLayoutState).toBe("function");
  document.body.innerHTML = `<section id="peer"><div data-slot="window" data-active="true"><div data-slot="search" data-active="true"><input data-slot="input" value="peer"></div><button>peer</button></div></section><section id="owner"><div data-slot="window" data-active="true"><div data-slot="search" data-active="true"><input data-slot="input" value="own"></div><button>owner</button></div></section>`;
  const root = document.querySelector<HTMLElement>("#owner")!, target = root.querySelector("button")!, input = root.querySelector("input")!;
  const peer = document.querySelector<HTMLInputElement>("#peer input")!;
  const seen = vi.fn(), wrong = vi.fn();
  input.addEventListener("ui-search-line-draft", seen); peer.addEventListener("ui-search-line-draft", wrong);
  target.focus();
  const event = { key: "x", target, ctrlKey: false, metaKey: false, altKey: false, defaultPrevented: false, isComposing: false };
  expect(queryWindowSearchInput(false, target)).toBe(input);
  expect(routeWindowSearchKeydown({ input: { onChange: vi.fn() } }, event)).toBe(true);
  expect(seen).toHaveBeenCalledOnce(); expect((seen.mock.calls[0]![0] as CustomEvent).detail.text).toBe("ownx"); expect(wrong).not.toHaveBeenCalled();
  root.querySelector('[data-slot="window"]')!.removeAttribute("data-active");
  expect(focusActiveSearchInput(root)).toBe(false); expect(document.activeElement).toBe(target);
});

it("does not route printable input from an unrelated editable field", () => {
  document.body.innerHTML = `<div data-slot="window" data-active="true"><div data-slot="search" data-active="true"><input data-slot="input"></div><input id="other"></div>`;
  const other = document.querySelector<HTMLInputElement>("#other")!; other.focus();
  const event = { key: "x", target: other, ctrlKey: false, metaKey: false, altKey: false, defaultPrevented: false, isComposing: false };
  const onChange = vi.fn();
  expect(routeWindowSearchKeydown({ input: { onChange } }, event)).toBe(false); expect(onChange).not.toHaveBeenCalled();
});

it("keeps deferred focus with the original active input and mode", async () => {
  document.body.innerHTML = `<section id="mode"><div data-slot="window" data-active="true"><div data-slot="search" data-active="true"><input data-slot="input"></div><button id="viewport">viewport</button></div></section><button id="outside">outside</button>`;
  const root = document.querySelector<HTMLElement>("#mode")!, viewport = root.querySelector<HTMLButtonElement>("#viewport")!, field = root.querySelector<HTMLInputElement>("input")!, outside = document.querySelector<HTMLButtonElement>("#outside")!;
  let current: HTMLElement | null = root;
  const route = (event: KeyboardEvent) => routeModeWindowSearchKeydownV1(root, () => current, { input: { onChange: vi.fn() } }, event);
  document.addEventListener("keydown", route);
  try {
    viewport.focus();
    viewport.dispatchEvent(new KeyboardEvent("keydown", { key: "a", bubbles: true, cancelable: true }));
    await Promise.resolve();
    expect(document.activeElement).toBe(field);
    viewport.focus();
    viewport.dispatchEvent(new KeyboardEvent("keydown", { key: "b", bubbles: true, cancelable: true }));
    outside.focus();
    await Promise.resolve();
    expect(document.activeElement).toBe(outside);
    viewport.focus();
    viewport.dispatchEvent(new KeyboardEvent("keydown", { key: "c", bubbles: true, cancelable: true }));
    current = null;
    await Promise.resolve();
    expect(document.activeElement).toBe(viewport);
    current = root;
    viewport.dispatchEvent(new KeyboardEvent("keydown", { key: "d", bubbles: true, cancelable: true }));
    root.querySelector('[data-slot="window"]')!.removeAttribute("data-active");
    await Promise.resolve();
    expect(document.activeElement).toBe(viewport);
    root.querySelector('[data-slot="window"]')!.setAttribute("data-active", "true");
    viewport.dispatchEvent(new KeyboardEvent("keydown", { key: "e", bubbles: true, cancelable: true }));
    field.replaceWith(field.cloneNode());
    await Promise.resolve();
    expect(document.activeElement).toBe(viewport);
    const external = new KeyboardEvent("keydown", { key: "x", bubbles: true, cancelable: true });
    outside.focus(); outside.dispatchEvent(external);
    expect(external.defaultPrevented).toBe(false);
  } finally { document.removeEventListener("keydown", route); }
});

it("keeps Space, Escape and engagement routing in the owning window", () => {
  document.body.innerHTML = `<div data-slot="window" data-active="true"><div data-slot="search" data-active="true"><input data-slot="input" value="peer"></div><div data-engagement-viewport tabindex="0">peer</div></div><div data-slot="window" data-active="true"><div data-slot="search" data-active="true"><input data-slot="input" value="owner"></div><div data-engagement-viewport tabindex="0">owner</div></div>`;
  const windows = document.querySelectorAll<HTMLElement>('[data-slot="window"]'), target = windows[1]!.querySelector<HTMLElement>("[data-engagement-viewport]")!, field = windows[1]!.querySelector("input")!, peer = windows[0]!.querySelector("input")!;
  const changes = vi.fn(), wrong = vi.fn(), submit = vi.fn(), abort = vi.fn();
  field.addEventListener("ui-search-line-draft", changes); peer.addEventListener("ui-search-line-draft", wrong); target.focus();
  const event = (key: string) => ({ key, target, ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, defaultPrevented: false, isComposing: false });
  expect(routeWindowSearchSpace({ input: { onSubmit: submit } }, event(" "))).toBe(true);
  expect(submit).toHaveBeenCalledWith("owner");
  field.focus();
  expect(routeEngagementKey({ sessionActive: true, input: { onSubmit: submit }, possibles: [{ id: "confirm", label: "Confirm", shortcut: "Enter" }] }, event("Enter"))).not.toBeNull();
  expect(submit).toHaveBeenLastCalledWith("owner");
  target.focus();
  expect(routeWindowSearchEscape({ input: { onAbort: abort } }, event("Escape"), { chromeVisible: true, actionActive: true })).toBe(true);
  expect(changes).toHaveBeenCalledOnce(); expect(wrong).not.toHaveBeenCalled(); expect(abort).toHaveBeenCalledOnce();
});
