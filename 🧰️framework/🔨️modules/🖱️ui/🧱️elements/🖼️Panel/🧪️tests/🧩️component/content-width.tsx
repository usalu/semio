// #region 🔌️Adapters
import { cleanup, render } from "@testing-library/react";
import * as React from "react";
import { afterEach, beforeAll, describe, expect, it } from "vitest";
import { Panel } from "../../🟦️.tsx";
import { singleTreeLeaf } from "../../../🧭️PanelTabBar/🟦️.tsx";
import { panelWidthStyleV1 } from "../../📐️panel-fit/🟦️.ts";
import widthCases from "./content-width.json";
// #endregion 🔌️Adapters

/** 📏️ An open panel is as wide as its widest row. */
// #region 📏️ContentWidth
const description = "Removes the current selection from the artifact and keeps it for pasting";
const item = { id: "cut", label: "Cut", description, actions: [] };
const edit = singleTreeLeaf({ id: "edit", icon: () => null, name: "Edit", order: 0, tree: { sections: [{ id: "edit.root", label: "Edit", items: [item] }] } });
const tabs = [{ kind: "branch" as const, id: "command", icon: () => null, name: "Command", children: [edit] }];

type Anchor = "top-left" | "top-middle" | "top-right" | "bottom-left" | "bottom-middle" | "bottom-right";

const mount = (anchor: Anchor, size = 234, tabBarHost: "chrome" | "panel" = "chrome") => {
  const view = render(<Panel anchor={anchor} visible size={size} tabs={tabs} activeTabPath={["command", "edit"]} tabBarHost={tabBarHost} />);
  return { view, root: view.container.querySelector<HTMLElement>('[data-slot="panel"]')! };
};

const declaredWidthClasses = (element: Element) => (element.className.toString().match(/(?:^|\s)(?:w-0|w-min|w-\[0[a-z%]*\]|max-w-0|max-w-min|basis-0|min-w-\[0[a-z%]*\])(?=\s|$)/g) ?? []).map((match) => match.trim());

describe("📏️ a floating panel sizes to its content", () => {
  beforeAll(() => {
    Element.prototype.scrollIntoView = () => undefined;
  });
  afterEach(cleanup);

  it.each(["bottom-left", "bottom-middle", "bottom-right"] as const)("%s takes its content width, bounded below by the request and above by the viewport", (anchor) => {
    const { root } = mount(anchor, 234);
    expect(root.style.width).toBe("fit-content");
    expect(root.style.minWidth).toBe("min(234px, 45vw, 100%)");
    expect(root.style.maxWidth).toBe("min(90vw, 100%)");
  });

  it.each(["top-left", "top-middle", "top-right"] as const)("%s sizes to its content like a footer panel, never pinned to the requested px", (anchor) => {
    for (const host of ["chrome", "panel"] as const) {
      const { root } = mount(anchor, 300, host);
      expect(root.style.width, `${anchor}:${host}`).toBe("fit-content");
      expect(root.style.minWidth, `${anchor}:${host}`).toBe("min(300px, 45vw, 100%)");
      expect(root.style.maxWidth, `${anchor}:${host}`).toBe("min(90vw, 100%)");
      expect(root.className).not.toMatch(/(?:^|\s)w-\[?\d+/);
      cleanup();
    }
  });

  it.each(widthCases)("applies the available pane width $available", ({ requested, available, maxWidth, minWidth }) => {
    const actual = panelWidthStyleV1(requested, available);
    const style = document.createElement("div").style;
    style.maxWidth = maxWidth;
    style.minWidth = minWidth;
    expect(actual.maxWidth).toBe(style.maxWidth);
    expect(actual.minWidth).toBe(style.minWidth);
  });

  it("never pins the open width to the requested size or to the tab strip width", () => {
    const { root } = mount("bottom-left");
    expect(root.style.width).not.toMatch(/px|vw/);
    expect(root.style.width).toBe(panelWidthStyleV1(234).width);
    expect(root.querySelector('[data-slot="window-chrome-cap"]')!.className).toMatch(/(?:^|\s)w-full(?:\s|$)/);
    expect(root.querySelector('[data-slot="window-chrome-cap"]')!.className).not.toMatch(/(?:^|\s)w-fit(?:\s|$)/);
  });

  it("keeps the label and description free of zero and min-content widths", () => {
    const { view } = mount("bottom-left");
    const label = view.getByText("Cut");
    const described = view.getByText(description);
    for (const element of [label, described]) {
      const chain = [element, ...(function* () { for (let node = element.parentElement; node && !node.matches('[data-slot="panel"]'); node = node.parentElement) yield node; })()];
      expect(chain.flatMap(declaredWidthClasses)).toEqual([]);
    }
    expect(label.className).toContain("truncate");
    expect(label.className).toContain("min-w-0");
  });
});
// #endregion 📏️ContentWidth
