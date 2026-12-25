import { act, createElement } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, expect, it } from "vitest";
import { Tree } from "../../🟦️.tsx";

const names = ["Create View…", "Set View…", "Set Tool Option…", "Export Schedule", "Draw Section Tool", "Draw Elevation Tool", "Arm Place View", "Set Camera", "Toggle Snap…", "Select Tool", "Wall Tool", "Column Tool"];
const sections = [{ id: "actions", label: "Actions", defaultOpen: true, items: names.map((name, index) => ({ id: `row-${index}`, label: index % 2 === 0 ? createElement("span", { title: "about" }, name) : name })) }];
const containers: HTMLElement[] = [];

afterEach(() => containers.splice(0).forEach((container) => container.remove()));

async function search(query: string): Promise<HTMLElement> {
  const container = document.body.appendChild(document.createElement("div"));
  containers.push(container);
  await act(async () => createRoot(container).render(createElement(Tree, { sections })));
  const input = container.querySelector<HTMLInputElement>('input[type="search"]')!;
  expect(input.placeholder).not.toContain("[object");
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(input, query);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
  return container;
}

it("keeps the rows whose shown words match, element labels included", async () => {
  const container = await search("create");
  expect(container.querySelectorAll('[role="treeitem"]')).toHaveLength(1);
  expect(container.textContent).toContain("Create View…");
});

it("says on screen that nothing matches", async () => {
  const container = await search("zzz");
  expect(container.querySelectorAll('[role="treeitem"]')).toHaveLength(0);
  const status = container.querySelector('[data-slot="tree-search-status"]')!;
  expect(status.textContent?.trim()).not.toBe("");
  expect(status.className).not.toContain("sr-only");
});

it("marks the tree while it shows hits only, and keeps the field and its text while the host delivers a part of the rows", async () => {
  const container = document.body.appendChild(document.createElement("div"));
  containers.push(container);
  const root = createRoot(container);
  await act(async () => root.render(createElement(Tree, { sections })));
  const input = container.querySelector<HTMLInputElement>('input[type="search"]')!;
  expect(container.querySelector("[data-tree-filtered]")).toBeNull();
  await act(async () => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!.call(input, "wall");
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
  expect(container.querySelector("[data-tree-filtered]")).not.toBeNull();
  const partial = [{ ...sections[0]!, window: { total: names.length + 1, offset: 0, rowExtent: "standard" as const } }];
  await act(async () => root.render(createElement(Tree, { sections: partial })));
  expect(container.querySelector('input[type="search"]')).toBe(input);
  expect(input.value).toBe("wall");
  expect(container.querySelector("[data-tree-filtered]")).toBeNull();
  await act(async () => root.render(createElement(Tree, { sections })));
  expect(container.querySelectorAll('[role="treeitem"]')).toHaveLength(1);
});
