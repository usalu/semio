import { createElement } from "react";
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import matches from "./matches.json";
import { Tree } from "../../🟦️.tsx";

const names = ["Create View…", "Set View…", "Set Tool Option…", "Export Schedule", "Draw Section Tool", "Draw Elevation Tool", "Arm Place View", "Set Camera", "Toggle Snap…", "Select Tool", "Wall Tool", "Column Tool"];
const sections = [{ id: "actions", label: "Actions", defaultOpen: true, items: names.map((name, index) => ({ id: `row-${index}`, label: index % 2 === 0 ? createElement("span", { title: "about" }, name) : name })) }];
afterEach(cleanup);

function search(query: string) {
  const view = render(<Tree sections={sections} />);
  const input = view.getByRole("searchbox") as HTMLInputElement;
  expect(input.placeholder).not.toContain("[object");
  expect(view.container.querySelector("[data-tree-filtered]")).toBeNull();
  fireEvent.change(input, { target: { value: query } });
  return { ...view, input };
}

const visibleIds = (container: HTMLElement) => Array.from(container.querySelectorAll('[role="treeitem"]'), row => row.id);

it.each(matches)("keeps the ancestor and the matching row for $query", ({ query, visible, label }) => {
  const { container } = search(query);
  expect(visibleIds(container)).toEqual(visible);
  expect(container.textContent).toContain(label);
});

it("says on screen that nothing matches", () => {
  const { container } = search("zzz");
  expect(container.querySelectorAll('[role="treeitem"]')).toHaveLength(0);
  const status = container.querySelector('[data-slot="tree-search-status"]')!;
  expect(status.textContent?.trim()).not.toBe("");
  expect(status.className).not.toContain("sr-only");
});

it("marks the tree while it shows hits only, and keeps the field and its text while the host delivers a part of the rows", () => {
  const { container, input, rerender } = search("wall");
  expect(container.querySelector("[data-tree-filtered]")).not.toBeNull();
  const partial = [{ ...sections[0]!, window: { total: names.length + 1, offset: 0, rowExtent: "standard" as const } }];
  rerender(<Tree sections={partial} />);
  expect(container.querySelector('input[type="search"]')).toBe(input);
  expect(input.value).toBe("wall");
  expect(container.querySelector("[data-tree-filtered]")).toBeNull();
  rerender(<Tree sections={sections} />);
  expect(visibleIds(container)).toEqual(matches.find(row => row.query === "wall")!.visible);
});
