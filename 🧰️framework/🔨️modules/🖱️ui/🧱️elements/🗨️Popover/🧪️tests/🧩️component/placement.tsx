import * as React from "react";
import { fireEvent, render } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import clamp from "lodash/clamp";
import { Popover, PopoverContent, PopoverTrigger, resolvePopoverPlacement } from "../../🟦️.tsx";
import vectors from "../../../../🧪️tests/🧫️fixtures/📍️overlay-placement/🔣️.json";
import { ShellScopeContext, type ShellScope } from "../../../🐚️ShellScope/🟦️.tsx";

afterEach(() => vi.restoreAllMocks());

describe("floating placement", () => {
  it("resolves every shared vector the Rust positioner is also held to", () => {
    for (const c of vectors.cases) {
      const a = c.anchor;
      const result = resolvePopoverPlacement({ left: a.x, top: a.y, width: a.width, height: a.height, right: a.x + a.width, bottom: a.y + a.height }, c.content, c.viewport, c.side as "top", c.align as "start", c.sideOffset, c.alignOffset, c.collisionPadding, c.rtl, c.avoidCollisions);
      expect({ side: result.side, left: result.left, top: result.top }, c.name).toEqual(c.expected);
    }
  });
  it("mounts the default popover against the shared anchor edge", () => {
    const row = vectors.cases.find(c => c.usePopoverDefaults)!;
    const { anchor, content, expected } = row;
    vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (this: HTMLElement) {
      return this.getAttribute("data-slot") === "popover-trigger"
        ? new DOMRect(anchor.x, anchor.y, anchor.width, anchor.height)
        : new DOMRect(0, 0, content.width, content.height);
    });
    const view = render(<Popover open><PopoverTrigger>Open</PopoverTrigger><PopoverContent>Body</PopoverContent></Popover>);
    const panel = view.getByRole("dialog");
    expect(panel.style.top).toBe(`${anchor.y + anchor.height}px`);
    expect(panel.style.left).toBe(`${expected.left}px`);
    expect(panel.dataset.side).toBe(expected.side);
  });

  it("matches an independent clamp reference for detached viewport placement", () => {
    for (const left of [-100, 0, 50, 500]) {
      for (const top of [-100, 0, 50, 500]) {
        const result = resolvePopoverPlacement({ left, right: left + 40, top, bottom: top + 20, width: 40, height: 20 }, { width: 80, height: 50 }, { width: 300, height: 220 }, "bottom", "start", 4, 0, 8, false, true);
        const flipped = top + 74 > 212 && top - 54 >= 8;
        expect([result.left, result.top]).toEqual([clamp(left, 8, 212), clamp(flipped ? top - 54 : top + 24, 8, 162)]);
      }
    }
  });
  it("uses a flush chrome default, retains explicit offsets and keeps flipped borders complete", () => {
    vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (this: HTMLElement) {
      return (this.getAttribute("data-slot") === "popover-trigger"
        ? { left: 100, right: 140, top: 100, bottom: 120, width: 40, height: 20 }
        : { width: 80, height: 50 }) as DOMRect;
    });
    const menu = (offset?: number) => <div data-window-frame><Popover open><PopoverTrigger>Open</PopoverTrigger><PopoverContent side="bottom" sideOffset={offset}>Body</PopoverContent></Popover></div>;
    const { getByRole, rerender } = render(menu());
    const content = getByRole("dialog");
    expect(content.style.top).toBe("120px");
    expect(content.hasAttribute("data-shared-border-frame")).toBe(true);
    rerender(menu(6));
    expect(content.style.top).toBe("126px");
    expect(content.hasAttribute("data-shared-border-attached")).toBe(false);
    const result = resolvePopoverPlacement({ left: 10, right: 50, top: 180, bottom: 200, width: 40, height: 20 }, { width: 80, height: 50 }, { width: 300, height: 220 }, "bottom", "start", 0, 0, 8, false, true);
    expect(result).toMatchObject({ side: "top", top: 130 });
  });

  it("docks flush against a trigger outside a frame by default", () => {
    vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (this: HTMLElement) {
      return (this.getAttribute("data-slot") === "popover-trigger"
        ? { left: 100, right: 140, top: 100, bottom: 120, width: 40, height: 20 }
        : { width: 80, height: 50 }) as DOMRect;
    });
    const { getByRole } = render(<Popover open><PopoverTrigger>Open</PopoverTrigger><PopoverContent side="bottom">Body</PopoverContent></Popover>);
    expect(getByRole("dialog").style.top).toBe("120px");
  });

  it("uses the shell portal rather than a clipped trigger ancestor or body", () => {
    const layer = document.createElement("div");
    document.body.append(layer);
    const scope = { portalLayerRef: { current: layer } } as unknown as ShellScope;
    const { getByRole, unmount } = render(<ShellScopeContext.Provider value={scope}><div style={{ overflow: "hidden" }}><Popover open><PopoverTrigger>Open</PopoverTrigger><PopoverContent>Body</PopoverContent></Popover></div></ShellScopeContext.Provider>);
    expect(getByRole("dialog").parentElement).toBe(layer);
    fireEvent.keyDown(document, { key: "Escape" });
    unmount();
    layer.remove();
  });
});
