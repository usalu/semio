import { afterEach, describe, expect, it, vi } from "vitest";
import cases from "./ownership.json";
import { captureEditorSurfaceOwner } from "../../⌨️editor-input/🟦️.ts";
import { attachTouchContextMenuV1 } from "../🟦️.ts";

function setup() {
  document.body.innerHTML = '<div data-shell-id="one"><div data-slot="window"><div data-surface-id="scene"><span></span></div></div></div><div data-shell-id="two"></div>';
  const shell = document.querySelector<HTMLElement>('[data-shell-id="one"]')!;
  const other = document.querySelector<HTMLElement>('[data-shell-id="two"]')!;
  const window = shell.firstElementChild as HTMLElement;
  const surface = window.firstElementChild as HTMLElement;
  const target = surface.firstElementChild as HTMLElement;
  return { shell, other, window, surface, target };
}
function change(row: ReturnType<typeof setup>, kind: string) {
  if (kind === "shell") row.other.append(row.window);
  if (kind === "shell-id") row.shell.dataset.shellId = "reused";
  if (kind === "inert") row.window.setAttribute("inert", "");
  if (kind === "fault") row.window.setAttribute("data-shell-fault-boundary", "failure");
  if (kind === "identity") row.surface.dataset.surfaceId = "other";
}
function touch(target: Element, kind: string) {
  const event = new MouseEvent(kind, { bubbles: true, cancelable: true, clientX: 4, clientY: 6 });
  Object.defineProperties(event, { pointerType: {value:"touch"}, pointerId: {value:1} });
  target.dispatchEvent(event);
}
afterEach(() => { vi.useRealTimers(); document.body.innerHTML = ""; });
describe("held surface ownership", () => {
  it.each(cases)("fences $change", ({change: mutation, allowed}) => {
    const row = setup(); const owns = captureEditorSurfaceOwner(row.surface, row.target);
    expect(owns()).toBe(true); change(row, mutation); expect(owns()).toBe(allowed);
  });
  it.each(cases)("fences timer menu after $change", ({change: mutation, allowed}) => {
    vi.useFakeTimers(); const row = setup(); const menu = vi.fn(); row.surface.addEventListener("contextmenu", menu);
    const detach = attachTouchContextMenuV1(row.surface, { holdMs: 200, slopPx: 8 });
    touch(row.target, "pointerdown"); change(row, mutation); vi.advanceTimersByTime(200);
    expect(menu).toHaveBeenCalledTimes(allowed ? 1 : 0); detach();
  });
  it("stops a native menu when held synchronously moves the window to another shell", () => {
    const row = setup(); const menu = vi.fn(); row.surface.addEventListener("contextmenu", menu);
    const detach = attachTouchContextMenuV1(row.surface, { holdMs: 200, slopPx: 8, held: () => row.other.append(row.window) });
    touch(row.target, "pointerdown"); const event = new MouseEvent("contextmenu", { bubbles:true, cancelable:true, button:2 });
    expect(row.target.dispatchEvent(event)).toBe(false); expect(menu).not.toHaveBeenCalled(); detach();
  });
  it.each(["identity", "inert", "fault"])("stops a native menu if held changes %s", (mutation) => {
    const row = setup(); const menu = vi.fn(); row.surface.addEventListener("contextmenu", menu);
    const detach = attachTouchContextMenuV1(row.surface, { holdMs: 200, slopPx: 8, held: () => change(row, mutation) });
    touch(row.target, "pointerdown"); const event = new MouseEvent("contextmenu", { bubbles:true, cancelable:true, button:2 });
    expect(row.target.dispatchEvent(event)).toBe(false); expect(menu).not.toHaveBeenCalled(); detach();
  });
  it("does not route a native menu from a nested window", () => {
    const row = setup(); const nested = document.createElement("div"); nested.dataset.slot = "window"; row.surface.append(nested);
    const menu = vi.fn(); row.surface.addEventListener("contextmenu", menu);
    const detach = attachTouchContextMenuV1(row.surface, { holdMs: 200, slopPx: 8 });
    touch(row.target, "pointerdown"); const event = new MouseEvent("contextmenu", { bubbles:true, cancelable:true, button:2 });
    expect(nested.dispatchEvent(event)).toBe(false); expect(menu).not.toHaveBeenCalled(); detach();
  });
  it("lets the original native menu reach its surface once", () => {
    const row = setup(); const menu = vi.fn(); row.surface.addEventListener("contextmenu", menu);
    const detach = attachTouchContextMenuV1(row.surface, { holdMs: 200, slopPx: 8 });
    touch(row.target, "pointerdown"); const event = new MouseEvent("contextmenu", { bubbles:true, cancelable:true, button:2 });
    expect(row.target.dispatchEvent(event)).toBe(true); expect(menu).toHaveBeenCalledTimes(1); detach();
  });
});
