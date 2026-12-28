import * as React from "react";
import { cleanup, fireEvent, render, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { TreeItem } from "../🍃️item/🟦️.tsx";
import { layouts } from "./branch-controls.json";
import fixture from "./🧫️fixtures/⌨️roving/ownership.json";
import { Tree } from "../🟦️.tsx";
import { applyRovingTabindexV1, handleTreeKeyDownV1 } from "../⌨️roving/🟦️.ts";
import { syncTreeSelectionPath } from "../🧷️path-marking/🟦️.ts";
import { resolveHoverRow } from "../🧭️hover-path/🟦️.ts";
import { retainTreeWindowFocus } from "../🎯️focus/🟦️.ts";
import { startTreeRowActionSweepV1 } from "../🧹️sweep/🟦️.ts";

afterEach(cleanup);

function mount() {
  const row = (id: string) => <div key={id} role="treeitem" id={id} data-slot="tree-item-row" tabIndex={-1}>
    <button type="button" data-row-action-sweep="paint" data-row-action-member={id}>{id}</button>
  </div>;
  const view = render(<div role="tree" onKeyDown={event => handleTreeKeyDownV1(event.currentTarget, event.nativeEvent)}>
    {row(fixture.outer[0]!)}
    <div role="tree">{fixture.nested.map(row)}</div>
    {row(fixture.outer[1]!)}
  </div>);
  const [outer, nested] = view.getAllByRole("tree") as [HTMLElement, HTMLElement];
  return { outer, nested, child: nested.lastElementChild as HTMLElement };
}

it.each(fixture.moves)("moves $key within the owning list", ({ key, start, target }) => {
  const { outer, nested, child } = mount();
  applyRovingTabindexV1(nested, child);
  const current = outer.querySelector<HTMLElement>("#"+start)!;
  applyRovingTabindexV1(outer, current);
  current.focus();
  fireEvent.keyDown(current, { key });
  expect(document.activeElement?.id).toBe(target);
  expect(child.tabIndex).toBe(0);
});

it("keeps selections with repeated row IDs independent", () => {
  const { outer, nested } = mount();
  syncTreeSelectionPath(nested, fixture.selection);
  const marked = () => nested.querySelector("[data-tree-selection-path]")?.id;
  expect(marked()).toBe(fixture.selection[0]);
  syncTreeSelectionPath(outer, []);
  expect(marked()).toBe(fixture.selection[0]);
});

it("resolves hover paths once in the innermost editor", () => {
  const { outer, nested, child } = mount();
  expect(resolveHoverRow(child, nested)).toBe(child);
  expect(resolveHoverRow(child, outer)).toBeNull();
});

it("sweeps only members of the initiating editor", () => {
  const { outer } = mount();
  const start = outer.querySelector("button")!;
  const end = outer.lastElementChild!;
  const commit = vi.fn();
  const prior = Object.getOwnPropertyDescriptor(document, "elementFromPoint");
  Object.defineProperty(document, "elementFromPoint", { configurable: true, value: () => end });
  try {
    startTreeRowActionSweepV1(start, 5, { key: "paint", member: start.textContent!, commit });
    const pointer = (type: string, pointerId: number) => {
      const event = new MouseEvent(type, { bubbles: true });
      Object.defineProperty(event, "pointerId", { value: pointerId });
      fireEvent(document, event);
    };
    pointer("pointermove", 6);
    pointer("pointerup", 6);
    expect(commit).not.toHaveBeenCalled();
    pointer("pointermove", 5);
    pointer("pointerup", 5);
    expect(commit).toHaveBeenCalledWith(fixture.sweep);
  } finally {
    if (prior) Object.defineProperty(document, "elementFromPoint", prior);
    else Reflect.deleteProperty(document, "elementFromPoint");
  }
});

it.each(fixture.interruptions)("delivers delayed focus only while current, interruption %s", async interruption => {
  const { outer, nested, child } = mount();
  const owner = document.createElement("div");
  owner.dataset.treeWindowPath = fixture.window.path;
  const spacer = document.createElement("div");
  spacer.dataset.treeWindowSpacer = "trailing";
  spacer.scrollIntoView = vi.fn();
  owner.append(spacer);
  outer.append(owner);
  const other = owner.cloneNode(false) as HTMLElement;
  nested.append(other);
  const row = document.createElement("button");
  row.dataset.treeWindowRow = "3";
  row.setAttribute("aria-posinset", String(fixture.window.target));
  const pending = retainTreeWindowFocus(outer);
  try {
    outer.querySelector("button")!.focus();
    expect(pending.seek(owner, fixture.window.target)).toBe(true);
    const chosen = interruption === "child" ? child : interruption === "after" ? outer.querySelector<HTMLElement>("#after")! : null;
    chosen?.focus();
    other.append(row.cloneNode(true));
    owner.append(row);
    await Promise.resolve();
    expect(document.activeElement === (chosen ?? row)).toBe(true);
  } finally {
    pending.dispose();
  }
});

it("does not rename the host row when the nested editor has no rename action", async () => {
  const inner = <Tree sections={[{ id: "inner", label: "Inside", defaultOpen: true, items: [{ id: "same", label: "Nested", onClick: vi.fn() }] }]} />;
  const view = render(<Tree sections={[{ id: "outer", label: "Outside", defaultOpen: true, items: [
    { id: "same", label: "Host", rename: { value: "Host", commit: vi.fn() } }, { id: "editor", label: "Editor", content: inner, defaultOpen: true },
  ] }]} />);
  const label = view.getByRole("button", { name: "Nested" });
  label.focus();
  fireEvent.keyDown(label, { key: "F2" });
  expect(view.container.querySelector('[data-slot="tree-rename"]')).toBeNull();
});

it("keeps a pending window move across replacement of the focused row", async () => {
  const { outer } = mount();
  const owner = document.createElement("div");
  owner.dataset.treeWindowPath = fixture.window.path;
  outer.append(owner);
  owner.innerHTML = '<div role="treeitem" tabindex="0" data-tree-window-row="2" aria-posinset="3"></div><div data-tree-window-spacer="trailing"></div>';
  const before = owner.firstElementChild as HTMLElement;
  const spacer = owner.lastElementChild as HTMLElement;
  spacer.scrollIntoView = vi.fn();
  const pending = retainTreeWindowFocus(outer);
  try {
    before.focus();
    expect(pending.seek(owner, fixture.window.target)).toBe(true);
    before.remove();
    await Promise.resolve();
    const next = before.cloneNode(true) as HTMLElement;
    next.setAttribute("aria-posinset", String(fixture.window.target));
    owner.prepend(next);
    await waitFor(() => expect(document.activeElement === next).toBe(true));
  } finally {
    pending.dispose();
  }
});

it.each(layouts)("keeps row events and disclosure with its owner property=$property sortable=$sortable", ({ property, sortable }) => {
  const { initial, requested, clicks } = fixture.disclosure;
  const onClick = vi.fn(), onOpenChange = vi.fn(), onPointerEnter = vi.fn(), onPointerLeave = vi.fn();
  const item = (sorting: boolean, open?: boolean) => (
    <TreeItem id="folder" focusPath={fixture.outer} label="Folder" layoutKind={property ? "property" : "default"} sortable={sorting} sortableId="folder"
      open={open} onClick={onClick} onOpenChange={onOpenChange} onPointerEnter={onPointerEnter} onPointerLeave={onPointerLeave}>
      <span>Body</span>
    </TreeItem>
  );
  const view = render(item(sortable, initial));
  const row = () => view.getByRole("treeitem");
  expect(row().dataset.treeFocusPath).toBe(JSON.stringify(fixture.outer));
  fireEvent.mouseEnter(row());
  fireEvent.mouseLeave(row());
  fireEvent.click(row());
  expect(onClick).toHaveBeenCalledTimes(clicks);
  expect(onOpenChange.mock.calls).toEqual([[requested]]);
  expect(onPointerEnter).toHaveBeenCalledOnce();
  expect(onPointerLeave).toHaveBeenCalledOnce();
  expect(row().getAttribute("aria-expanded")).toBe(String(initial));
  view.rerender(item(sortable, requested));
  expect(row().getAttribute("aria-expanded")).toBe(String(requested));
  view.rerender(item(!sortable, requested));
  expect(row().getAttribute("aria-expanded")).toBe(String(requested));
});

it.each(layouts)("preserves local disclosure when sorting changes property=$property sortable=$sortable", ({ property, sortable }) => {
  const item = (sorting: boolean) => (
    <TreeItem id="folder" label="Folder" layoutKind={property ? "property" : "default"} sortable={sorting} sortableId="folder">
      <span>Body</span>
    </TreeItem>
  );
  const view = render(item(sortable));
  fireEvent.click(view.getByRole("treeitem"));
  view.rerender(item(!sortable));
  expect(view.getByRole("treeitem").getAttribute("aria-expanded")).toBe(String(fixture.disclosure.requested));
});
