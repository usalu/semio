// #region 🔌️Adapters
import { cleanup, fireEvent, render } from "@testing-library/react";
import * as React from "react";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { Panel } from "../../🟦️.tsx";
import { singleTreeLeaf } from "../../../🧭️PanelTabBar/🟦️.tsx";
// #endregion 🔌️Adapters

// #region ✂️HeaderClipping
const leaf = (id: string, order: number) => singleTreeLeaf({ id, icon: () => null, name: id, order, tree: { sections: [{ id: `${id}.root`, label: id, items: [] }] } });
const tabs = [{ kind: "branch" as const, id: "tool", icon: () => null, name: "Tool", children: [leaf("select", 0), leaf("transform", 1)] }];

const mount = (anchor: "bottom-left" | "top-left" | "bottom-right", onActiveTabPathChange = vi.fn()) => {
  const view = render(<Panel anchor={anchor} visible size={300} tabs={tabs} activeTabPath={["tool", "select"]} onActiveTabPathChange={onActiveTabPathChange} tabBarHost="chrome" />);
  const stack = view.container.querySelector<HTMLElement>('[data-slot="window-chrome-stack"]')!;
  const cap = stack.querySelector<HTMLElement>('[data-slot="window-chrome-cap"]')!;
  const body = stack.querySelector<HTMLElement>('[data-slot="panel-content"]')!;
  return { stack, cap, body, onActiveTabPathChange, view };
};

describe("✂️ a panel header lies inside the clipping stack", () => {
  beforeAll(() => {
    Element.prototype.scrollIntoView = () => undefined;
  });
  afterEach(cleanup);

  it.each(["bottom-left", "bottom-right", "top-left"] as const)("%s reserves the header row inside the clip box instead of overlaying a content-sized stack", (anchor) => {
    const { stack, cap, body } = mount(anchor);
    expect(stack.className).toMatch(/(?:^|\s)overflow-clip(?:\s|$)/);
    expect(stack.className).toMatch(/(?:^|\s)grid(?:\s|$)/);
    expect(stack.className).not.toMatch(/(?:^|\s)flex(?:\s|$)/);
    expect(cap.parentElement).toBe(stack);
    expect(cap.className).not.toMatch(/(?:^|\s)absolute(?:\s|$)/);
    expect(cap.className).toContain("row-start-1");
    expect(body.className).toContain("row-start-1");
    expect(cap.className).toContain(anchor.startsWith("bottom") ? "self-end" : "self-start");
  });

  it("keeps the tabs inside the cap, inside the clip box, and clickable", () => {
    const { stack, cap, onActiveTabPathChange, view } = mount("bottom-left");
    const tablist = view.getByRole("tablist");
    expect(stack.contains(tablist)).toBe(true);
    expect(cap.contains(tablist)).toBe(true);
    expect(tablist.parentElement!.className).toContain("max-w-full");
    const tab = view.getAllByRole("tab").find((candidate) => candidate.textContent?.includes("transform"))!;
    fireEvent.click(tab);
    expect(onActiveTabPathChange).toHaveBeenCalledWith(["tool", "transform"]);
  });
});
// #endregion ✂️HeaderClipping
