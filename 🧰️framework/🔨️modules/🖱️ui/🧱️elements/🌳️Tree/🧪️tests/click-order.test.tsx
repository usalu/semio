import * as React from "react";
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/react";
import { Tree } from "../🟦️.tsx";
import { type TreeDataItem, type TreeDataSection } from "../📋️data/🟦️.ts";

afterEach(() => cleanup());

describe("🪜️ a parent row click issues its own select before it toggles the open state", () => {
  it("calls the row's onClick first and the host open-state channel second", () => {
    const log: string[] = [];
    const child: TreeDataItem = { id: "child", label: "Child" };
    const parent: TreeDataItem = { id: "parent", label: "Parent", items: [child], onClick: () => log.push("select") };
    const section: TreeDataSection = { id: "s", label: "S", defaultOpen: true, items: [parent] };
    const view = render(<Tree sections={[section]} openStates={{}} onOpenStateChange={(id, open) => log.push(`open:${id}:${open}`)} />);
    fireEvent.click(view.container.querySelector('[role="treeitem"][id*="parent"], [role="treeitem"]') as Element);
    expect(log[0]).toBe("select");
    expect(log.some((entry) => entry.startsWith("open:"))).toBe(true);
  });
});
