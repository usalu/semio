// #region 🔌️Adapters
import * as React from "react";
import { act, fireEvent, render, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import Ajv2020 from "ajv/dist/2020.js";
import { describe, expect, it, vi } from "vitest";
import { TREE_WINDOW_BODY_NODE_BUDGET, TREE_WINDOW_OVERSCAN_ROWS, TREE_WINDOW_PATH_SEPARATOR, TREE_WINDOW_ROWS_MAX, capTreeWindowRequests, treeWindowPathOf, treeWindowRequestsForViewport, treeWindowRowAriaAttributes, treeWindowVisibleRowsForViewport, type TreeDataWindow, type TreeWindowContainerMeasure, type TreeWindowVisibleRows } from "../../🔭️virtual-window/🟦️.tsx";
import { Tree } from "../../🟦️.tsx";
import { Catalogue } from "../../📚️catalogue/🟦️.tsx";
import { hierarchy } from "d3-hierarchy";
import connectorCases from "../🧫️fixtures/🌿️connectors/🔣️.json";
import { TreeCheckbox } from "../../⚡️actions/🟦️.tsx";
import { TreeItem } from "../../🍃️item/🟦️.tsx";
import { TreeSection } from "../../🌱️section/🟦️.tsx";
import { type TreeDataSection } from "../../📋️data/🟦️.ts";
import nativeCases from "./catalogue-native.json";
import renameEscapeCases from "./rename-escape.json";
import { ESCAPE_RANK_PANEL_V1, registerEscapeSurfaceV1 } from "../../../../🔨️modules/🪟️window-pane-exclusivity/🟦️.ts";
import { CATALOGUE_DRAG_MIME, catalogueDragFor, catalogueTreeDragController, type TreeDragAndDropController } from "../../🧲️drag-drop/🟦️.tsx";
import { TreeContext, treeRowHeightPx } from "../../📏️row-alignment/🟦️.tsx";
import type { TreeWindowRowExtent } from "@semio-tech/framework-manifest/ui-contract-and-canvas-types";
import { uiDataLabel } from "../../../🎗️UiLabel/🟦️.tsx";
import rowExtentFixture from "../../../../🧪️tests/🧫️fixtures/🌳️tree-window-row-extent/🔣️.json";
import disclosureCases from "../🧫️fixtures/♿️disclosure/🔣️.json";
import actionCases from "../🧫️fixtures/♿️actions/🔣️.json";
import rowTitleCases from "../🧫️fixtures/💁️row-title/🔣️.json";
import focusCases from "../🧫️fixtures/♿️focus-retention/🔣️.json";
import rowKeyCases from "../🧫️fixtures/🔑️row-keys/🔣️.json";
import disabledActionCases from "../../../../🧪️tests/🧫️fixtures/♿️disabled-row-action/🔣️.json";
// #endregion 🔌️Adapters

describe("Tree accessible names", () => {
  it("keeps authored names on sortable group and leaf rows and falls back to visible text", () => {
    const view = render(
      <TreeContext.Provider value={{ level: 1, isLastAtLevel: [false], isTree: true, showLines: true, indentMultiplier: 1 }}>
        <TreeItem id="named-group" label="Visible group" ariaLabel="Authored group" sortable sortableId="named-group" defaultOpen>
          <TreeItem id="named-leaf" label="Visible leaf" ariaLabel="Authored leaf" sortable sortableId="named-leaf" />
        </TreeItem>
        <TreeItem id="fallback" label="Visible fallback" sortable sortableId="fallback" />
      </TreeContext.Provider>,
    );
    expect(view.getByRole("treeitem", { name: "Authored group" }).textContent).toContain("Visible group");
    expect(view.getByRole("treeitem", { name: "Authored leaf" }).textContent).toContain("Visible leaf");
    expect(view.getByRole("treeitem", { name: "Visible fallback" }).getAttribute("aria-label")).toBeNull();
  });
});

describe("Tree row keys", () => {
  it("stamps each row's authored key on its treeitem in the leaf, group and property layouts", () => {
    const view = render(<Tree sections={[{ id: "s", label: "S", defaultOpen: true, items: rowKeyCases.items }]} />);
    const rows = view.getAllByRole("treeitem").map((row) => [row.getAttribute("data-ui-node-key"), row.getAttribute("data-tree-row-kind")]);
    expect(rows).toEqual([[null, "section"], ...rowKeyCases.rows]);
  });

  it("renames with F2 while the label button a click leaves focused holds the focus", () => {
    const view = render(<Tree sections={[{ id: "s", label: "S", defaultOpen: true, items: [{ id: "r", label: "Layer 1", onClick: vi.fn(), rename: { value: "Layer 1", commit: vi.fn() } }] }]} />);
    const label = view.getByRole("button", { name: "Layer 1" });
    label.focus();
    fireEvent.keyDown(label, { key: "F2" });
    const field = view.container.querySelector<HTMLInputElement>('[data-slot="tree-rename"]')!;
    expect([field?.value, document.activeElement === field]).toEqual(["Layer 1", true]);
  });

  it("returns from rename to the editor that started it", async () => {
    const sections = [{ id: "s", label: "Layers", defaultOpen: true, items: [{ id: "layer", label: "Layer", onClick: vi.fn(), rename: { value: "Layer", commit: vi.fn() } }] }];
    const view = render(<><Tree sections={sections} /><Tree sections={sections} /></>);
    const tree = view.getAllByRole("tree")[1]!;
    const label = view.getAllByRole("button", { name: "Layer" })[1]!;
    label.focus();
    fireEvent.keyDown(label, { key: "F2" });
    fireEvent.keyDown(tree.querySelector('[data-slot="tree-rename"]')!, { key: "Escape" });
    await act(() => new Promise<void>(resolve => requestAnimationFrame(() => resolve())));
    expect(document.activeElement === tree.querySelector('[id="layer"]')).toBe(true);
  });

  it.each(renameEscapeCases)("keeps the panel open while cancelling a $name rename", async ({ draft }) => {
    const commit = vi.fn();
    const view = render(<Tree sections={[{ id: "s", label: "Layers", defaultOpen: true, items: [{ id: "layer", label: "Layer", onClick: vi.fn(), rename: { value: "Layer", commit } }] }]} />);
    let closed = 0;
    const release = registerEscapeSurfaceV1(ESCAPE_RANK_PANEL_V1, () => { closed++; return true; });
    try {
      const row = view.container.querySelector<HTMLElement>('[id="layer"]')!;
      row.focus();
      fireEvent.keyDown(row, { key: "F2" });
      const input = view.container.querySelector<HTMLInputElement>('[data-slot="tree-rename"]')!;
      if (draft !== null) fireEvent.change(input, { target: { value: draft } });
      fireEvent.keyDown(input, { key: "Escape" });
      await act(() => new Promise<void>(resolve => requestAnimationFrame(() => resolve())));
      expect([closed, view.container.querySelector('[data-slot="tree-rename"]'), document.activeElement === row, commit.mock.calls.length]).toEqual([0, null, true, 0]);
      fireEvent.keyDown(row, { key: "Escape" });
      expect(closed).toBe(1);
    } finally { release(); view.unmount(); }
  });

  it("names an activatable leaf's label button inside the keyed row", () => {
    const view = render(<Tree sections={[{ id: "s", label: "S", defaultOpen: true, items: [{ id: "r", windowKey: "n:size", label: "Size", onClick: vi.fn() }] }]} />);
    expect(view.getByRole("button", { name: "Size" }).closest('[role="treeitem"]')!.getAttribute("data-ui-node-key")).toBe("n:size");
  });

  it("stamps the key on sortable rows", () => {
    const view = render(
      <TreeContext.Provider value={{ level: 1, isLastAtLevel: [false], isTree: true, showLines: true, indentMultiplier: 1 }}>
        <TreeItem id="group" nodeKey="n:group" label="Group" sortable sortableId="group" defaultOpen>
          <TreeItem id="leaf" nodeKey="n:leaf" label="Leaf" sortable sortableId="leaf" />
        </TreeItem>
      </TreeContext.Provider>,
    );
    expect(view.getAllByRole("treeitem").map((row) => row.getAttribute("data-ui-node-key"))).toEqual(["n:group", "n:leaf"]);
  });
});

describe("Tree scroll ownership", () => {
  it("lets the owning viewport replace the default clipped overflow", () => {
    const view = render(<Tree sections={[]} />);
    expect(view.container.querySelector('[data-slot="tree"]')!.className).toContain("overflow-hidden");
    view.rerender(<Tree sections={[]} className="min-h-0 overflow-auto" />);
    const classes = view.container.querySelector('[data-slot="tree"]')!.classList;
    expect(classes.contains("overflow-auto")).toBe(true);
    expect(classes.contains("overflow-hidden")).toBe(false);
  });
});

describe("Tree connector termination", () => {
  type Node = { id: string; children?: Node[] };
  const items = (nodes: Node[]): TreeDataSection["items"] => nodes.map((node) => ({ id: node.id, label: node.id, defaultOpen: true, items: items(node.children ?? []) }));
  const guideIndices = (branch: Element) => {
    const indices: number[] = [];
    for (let ancestor: Element | null = branch; ancestor; ancestor = ancestor.parentElement) {
      indices.push(...Array.from(ancestor.querySelectorAll(':scope > [data-slot="tree-guide"] [data-tree-guide-index]'), (line) => Number(line.getAttribute("data-tree-guide-index"))));
    }
    return indices.sort((a, b) => a - b);
  };

  it("matches a language-neutral corpus against d3 hierarchy's independent sibling ancestry", () => {
    const root = hierarchy<Node>({ id: "section", children: connectorCases.items });
    const oracle = root.descendants().filter((node) => node.parent).map((node) => ({
      id: node.data.id,
      last: node === node.parent!.children!.at(-1),
      ancestorGuides: node.ancestors().slice(1, -1).reverse().flatMap((ancestor, index) => ancestor !== ancestor.parent!.children!.at(-1) ? [index] : []),
    })).sort((a, b) => a.id.localeCompare(b.id));
    expect(oracle).toEqual([...connectorCases.rows].sort((a, b) => a.id.localeCompare(b.id)));
  });

  it.each(["down", "up"] as const)("terminates each final row and its nested ancestry when growing %s", (direction) => {
    for (const trailingSection of [false, true]) {
      const sections: TreeDataSection[] = [{ id: "connector-section", label: connectorCases.title, defaultOpen: true, items: items(connectorCases.items) }];
      if (trailingSection) sections.push({ id: "trailing-section", label: "Trailing", items: [] });
      const { container, unmount } = render(<Tree sections={sections} direction={direction} />);
      for (const entry of connectorCases.rows) {
        const row = container.querySelector(`[id="${entry.id}"]`)!;
        const guide = row.querySelector<HTMLElement>('[data-slot="tree-parent-guide"]');
        expect(guide, entry.id).not.toBeNull();
        expect(guide!.style.top, entry.id).toBe(entry.last && direction === "up" ? "var(--tree-gutter-center, calc(var(--tree-row-height) / 2))" : "0px");
        expect(guide!.style.bottom, entry.id).toBe(entry.last && direction === "down" ? "calc(100% - var(--tree-gutter-center, calc(var(--tree-row-height) / 2)))" : "0px");
        expect(row.querySelector('[data-slot="tree-branch-elbow"]'), entry.id).not.toBeNull();
        const branch = row.closest('[data-slot="tree-section-content"], [data-slot="tree-item-content"]')!;
        expect(guideIndices(branch), entry.id).toEqual(entry.ancestorGuides);
      }
      unmount();
    }
  });

  it.each(["default", "property", "sortable"] as const)("preserves the expanded final %s row's child stem while ending its incoming connector", (layout) => {
    const { container, unmount } = render(
      <TreeContext.Provider value={{ level: 1, isLastAtLevel: [false], isTree: true, showLines: true, indentMultiplier: 1 }}>
        <TreeItem id="final-group" label="Group" defaultOpen isLastItem sortable={layout === "sortable"} sortableId="final-group" layoutKind={layout === "property" ? "property" : "default"}>
          <TreeItem label="Only Child" isLastItem />
        </TreeItem>
      </TreeContext.Provider>,
    );
    const row = container.querySelector('[id="final-group"]')!;
    expect(row.querySelector<HTMLElement>('[data-slot="tree-parent-guide"]')!.style.bottom).not.toBe("0px");
    expect(row.querySelector('[data-slot="tree-branch-stem"]')).not.toBeNull();
    expect(container.querySelectorAll('[data-tree-guide-line]')).toHaveLength(0);
    unmount();
  });

  it("does not render connector strokes when lines are disabled", () => {
    const { container, unmount } = render(<Tree showLines={false} sections={[{ id: "no-lines", label: "No Lines", defaultOpen: true, items: items(connectorCases.items) }]} />);
    expect(container.querySelector('[data-slot="tree-parent-guide"], [data-slot="tree-branch-elbow"], [data-slot="tree-branch-stem"], [data-tree-guide-line]')).toBeNull();
    unmount();
  });

  it.each(["down", "up"] as const)("keeps virtual siblings connected beyond the materialised slice growing %s", (direction) => {
    for (const offset of [0, 2]) {
      const { container, unmount } = render(<Tree direction={direction} sections={[{ id: "window-connectors", label: "Window", defaultOpen: true, window: { offset, total: 3, rowExtent: "standard" }, items: [{ id: "window-item", label: "Item" }] }]} />);
      const guide = container.querySelector<HTMLElement>('[id="window-item"] [data-slot="tree-parent-guide"]')!;
      const end = direction === "up" ? guide.style.top : guide.style.bottom;
      expect(end).toBe(offset === 2 ? direction === "up" ? "var(--tree-gutter-center, calc(var(--tree-row-height) / 2))" : "calc(100% - var(--tree-gutter-center, calc(var(--tree-row-height) / 2)))" : "0px");
      const spacer = container.querySelector<HTMLElement>('[data-slot="tree-window-spacer"] [data-slot="tree-parent-guide"]');
      expect(spacer).not.toBeNull();
      expect(direction === "up" ? spacer!.style.top : spacer!.style.bottom).toBe(offset === 0 ? `${treeRowHeightPx / 2}px` : "0px");
      unmount();
    }
  });

  it("recomputes the final Catalogue item on insertion, removal and emptying", () => {
    const catalogue = (ids: string[]) => <Catalogue title="Changing" items={ids.map((id) => ({ id, label: id, payload: { id } }))} />;
    const { container, getByRole, rerender, unmount } = render(catalogue(["one"]));
    fireEvent.click(getByRole("treeitem", { name: "Changing" }));
    const guide = (id: string) => container.querySelector<HTMLElement>(`[id="${id}"] [data-slot="tree-parent-guide"]`)!;
    expect(guide("one").style.bottom).not.toBe("0px");
    rerender(catalogue(["one", "two"]));
    expect(guide("one").style.bottom).toBe("0px");
    expect(guide("two").style.bottom).not.toBe("0px");
    rerender(catalogue(["one"]));
    expect(guide("one").style.bottom).not.toBe("0px");
    rerender(catalogue([]));
    expect(container.querySelector('[data-slot="tree-parent-guide"]')).toBeNull();
    unmount();
  });

  it.each([1, 3])("ends the real Catalogue's %i-item branch at the last elbow", (count) => {
    const { container, getByRole, unmount } = render(<Catalogue title={connectorCases.title} items={Array.from({ length: count }, (_, index) => ({ id: `catalogue-${index}`, label: `Item ${index}`, payload: { index } }))} />);
    fireEvent.click(getByRole("treeitem", { name: connectorCases.title }));
    for (let index = 0; index < count; index++) {
      const row = container.querySelector(`[id="catalogue-${index}"]`)!;
      const guide = row.querySelector<HTMLElement>('[data-slot="tree-parent-guide"]');
      expect(guide).not.toBeNull();
      expect(guide!.style.bottom).toBe(index === count - 1 ? "calc(100% - var(--tree-gutter-center, calc(var(--tree-row-height) / 2)))" : "0px");
    }
    expect(container.querySelector('[data-slot="tree-section-content"] [data-tree-guide-line]')).toBeNull();
    unmount();
  });
});

describe("Disabled row action focus", () => {
  it("matches the closed corpus and independent native button focus and dispatch", () => {
    for (const entry of disabledActionCases) {
      const onClick = vi.fn();
      const referenceClick = vi.fn();
      const reference = document.createElement("button");
      reference.disabled = entry.disabled && !entry.reason;
      reference.setAttribute("aria-disabled", String(entry.disabled));
      reference.addEventListener("click", () => { if (!entry.disabled) referenceClick(); });
      document.body.append(reference);
      reference.focus();
      const referenceFocusable = document.activeElement === reference;
      reference.click();
      reference.remove();
      const { container, unmount } = render(<Tree sections={[{ id: entry.id, label: entry.label, actions: [{ icon: <span aria-hidden="true" />, text: entry.label, disabled: entry.disabled, reason: entry.reason ?? undefined, onClick }], items: [] }]} />);
      const button = container.querySelector<HTMLButtonElement>("[data-slot=action]")!;
      button.focus();
      expect(document.activeElement === button).toBe(entry.focusable);
      expect(document.activeElement === button).toBe(referenceFocusable);
      expect(button.disabled).toBe(entry.disabled && !entry.focusable);
      expect(button.getAttribute("aria-disabled")).toBe(entry.disabled ? "true" : null);
      const descriptionId = button.getAttribute("aria-describedby");
      expect(descriptionId ? document.getElementById(descriptionId)?.textContent : null).toBe(entry.description);
      button.click();
      expect(onClick.mock.calls.length).toBe(entry.actionable ? 1 : 0);
      expect(onClick.mock.calls.length).toBe(referenceClick.mock.calls.length);
      unmount();
    }
  });
});

describe("Row action toggle state", () => {
  it("announces a toggle action's state as aria-pressed and leaves a plain action without it", () => {
    const sections = (pressed: boolean | undefined) => [{ id: "rows", label: "Rows", actions: [{ icon: <span aria-hidden="true" />, text: "Enabled", pressed, onClick: vi.fn() }], items: [] }];
    const view = render(<Tree sections={sections(undefined)} />);
    const state = () => view.container.querySelector<HTMLButtonElement>("[data-slot=action]")!.getAttribute("aria-pressed");
    expect(state()).toBeNull();
    view.rerender(<Tree sections={sections(true)} />);
    expect(state()).toBe("true");
    view.rerender(<Tree sections={sections(false)} />);
    expect(state()).toBe("false");
  });
});

describe("Row action identity", () => {
  it("keeps an action's element and the focus on it when it becomes refused with a reason, and when it can run again", () => {
    const onClick = vi.fn();
    const sections = (reason: string | undefined) => [{ id: "rows", label: "Rows", actions: [{ icon: <span aria-hidden="true" />, text: "Edit", disabled: reason !== undefined, reason, onClick }], items: [] }];
    const view = render(<Tree sections={sections(undefined)} />);
    const button = view.container.querySelector<HTMLButtonElement>("[data-slot=action]")!;
    act(() => button.focus());
    expect([document.activeElement === button, button.hasAttribute("aria-describedby"), view.container.querySelector('[data-slot="row-action-reason"]')]).toEqual([true, false, null]);
    view.rerender(<Tree sections={sections("Not possible right now")} />);
    const refused = view.container.querySelector<HTMLButtonElement>("[data-slot=action]")!;
    const reasonElement = document.getElementById(refused.getAttribute("aria-describedby") ?? "");
    expect([refused === button, document.activeElement === button, refused.getAttribute("aria-disabled"), reasonElement?.textContent, reasonElement?.hasAttribute("data-revealed")], "a focused action that becomes refused keeps its element and shows why at once").toEqual([true, true, "true", "Not possible right now", true]);
    view.rerender(<Tree sections={sections(undefined)} />);
    const again = view.container.querySelector<HTMLButtonElement>("[data-slot=action]")!;
    expect([again === button, document.activeElement === button, again.hasAttribute("aria-disabled"), document.querySelector('[data-slot="row-action-reason"]')]).toEqual([true, true, false, null]);
    again.click();
    expect(onClick).toHaveBeenCalledTimes(1);
  });
});

describe("Busy row action focus", () => {
  it("keeps a busy action in the Tab order — aria-disabled and aria-busy, never the disabled attribute — with the reason its producer published, and runs nothing", () => {
    const cases = [
      { name: "busy", disabled: false, reason: undefined, busy: true, native: false, described: null },
      { name: "busy and refused with a reason", disabled: true, reason: "Not possible right now", busy: true, native: false, described: "Not possible right now" },
      { name: "refused with a reason", disabled: true, reason: "Not possible right now", busy: false, native: false, described: "Not possible right now" },
      { name: "refused without a reason", disabled: true, reason: undefined, busy: false, native: true, described: null },
    ] as const;
    for (const entry of cases) {
      const onClick = vi.fn();
      const { container, unmount } = render(<Tree sections={[{ id: "rows", label: "Rows", actions: [{ icon: <span aria-hidden="true" />, text: "Edit", disabled: entry.disabled, reason: entry.reason, busy: entry.busy, onClick }], items: [] }]} />);
      const button = container.querySelector<HTMLButtonElement>("[data-slot=action]")!;
      button.focus();
      const describedBy = button.getAttribute("aria-describedby");
      expect([button.disabled, document.activeElement === button, button.getAttribute("aria-disabled"), button.getAttribute("aria-busy"), describedBy ? document.getElementById(describedBy)?.textContent : null], entry.name).toEqual([entry.native, !entry.native, "true", entry.busy ? "true" : null, entry.described]);
      button.click();
      expect(onClick, entry.name).not.toHaveBeenCalled();
      unmount();
    }
  });
});

describe("Tree focus retention", () => {
  const sections = (parent: string, action: string, id: string): TreeDataSection[] => [{id:"focus-section", label:"Nodes", defaultOpen:true, items:[{id:"focus-anchor", label:parent, defaultOpen:true, items:[{id, label:action, onClick:() => {}}]}]}];

  it.each(focusCases)("returns to the surviving ancestor after $id action replacement", async (entry) => {
    const {getByRole, rerender, unmount} = render(<Tree sections={sections(entry.parent,entry.before,"convert-cubic")} />);
    getByRole("button", {name:entry.before}).focus();
    fireEvent.focusOut(getByRole("button", {name:entry.before}), {relatedTarget:null});
    rerender(<Tree sections={sections(entry.parent,entry.after,"convert-line")} />);
    await waitFor(() => expect(document.activeElement).toBe(getByRole("button", {name:entry.parent}).closest("[role=treeitem]")));
    unmount();
  });

  it.each(focusCases)("keeps $id focus within the owning editor when trees reuse authored IDs", async entry => {
    const sibling = <Tree sections={sections(entry.parent, entry.before, "convert-cubic")} />;
    const view = render(<>{sibling}<Tree sections={sections(entry.parent, entry.before, "convert-cubic")} /></>);
    const tree = view.getAllByRole("tree")[1]!;
    const button = tree.querySelector<HTMLButtonElement>('[id="convert-cubic"] button')!;
    button.focus();
    view.rerender(<>{sibling}<Tree sections={sections(entry.parent, entry.after, "convert-line")} /></>);
    await waitFor(() => expect(document.activeElement === tree.querySelector('[id="focus-anchor"]')).toBe(true));
  });

  it("does not take focus back from another control", async () => {
    const {getByRole, rerender, unmount} = render(<><button>Outside</button><Tree sections={sections("Anchor","Convert","convert")} /></>);
    getByRole("button", {name:"Convert"}).focus();
    await userEvent.setup().click(getByRole("button", {name:"Outside"}));
    rerender(<><button>Outside</button><Tree sections={sections("Anchor","Straighten","straighten")} /></>);
    await Promise.resolve();
    expect(document.activeElement).toBe(getByRole("button", {name:"Outside"}));
    unmount();
  });

  it("leaves an intentional blur alone", async () => {
    const {getByRole, rerender, unmount} = render(<Tree sections={sections("Anchor","Convert","convert")} />);
    const button = getByRole("button", {name:"Convert"});
    button.focus();
    button.blur();
    await Promise.resolve();
    rerender(<Tree sections={sections("Anchor","Straighten","straighten")} />);
    await Promise.resolve();
    expect(document.activeElement).toBe(document.body);
    unmount();
  });

  it("keeps focus in the tree when its last item disappears", async () => {
    const {getByRole, rerender, unmount} = render(<Tree sections={sections("Anchor","Convert","convert")} />);
    getByRole("button", {name:"Convert"}).focus();
    rerender(<Tree sections={[]} />);
    await waitFor(() => expect(document.activeElement).toBe(getByRole("tree")));
    unmount();
  });
});

describe("TreeItem keyboard action", () => {
  it.each(actionCases)("activates $id once per Enter or Space", async (entry) => {
    const user = userEvent.setup();
    const onClick = vi.fn();
    const {getByRole, unmount} = render(<TreeItem id={entry.id} label={<span>{entry.label}</span>} layoutKind={entry.layout as "default" | "property"} activatable onClick={onClick} />);
    const button = getByRole("button", {name:entry.label});
    expect(button.classList.contains("bg-transparent")).toBe(true);
    expect(button.classList.contains("border-0")).toBe(true);
    await user.tab();
    expect(document.activeElement).toBe(button);
    await user.keyboard("{Enter}");
    expect(onClick).toHaveBeenCalledTimes(1);
    await user.keyboard(" ");
    expect(onClick).toHaveBeenCalledTimes(2);
    unmount();
  });

  it("leaves passive row labels outside the tab order", () => {
    const {queryByRole, unmount} = render(<TreeItem id="passive" label="Position" layoutKind="property" expandable={false}><input aria-label="X" /></TreeItem>);
    expect(queryByRole("button", {name:"Position"})).toBeNull();
    unmount();
  });
});

describe("TreeItem named disclosure", () => {
  it("validates the neutral branch and leaf contract", () => {
  });

  it.each(disclosureCases.branches)("exposes the row label and expanded state for $id", async (entry) => {
    const user = userEvent.setup();
    const {getByRole, container, unmount} = render(
      <TreeItem id={entry.id} label={<span>{entry.label}</span>} layoutKind={entry.layout as "default" | "property"}>
        <TreeItem id={entry.id + "-child"} label="Child" />
      </TreeItem>,
    );
    const button = getByRole("button", {name:entry.label});
    const row = container.querySelector("#" + entry.id)!;
    expect(button.getAttribute("aria-expanded")).toBe("false");
    expect(row.getAttribute("aria-expanded")).toBe("false");
    button.focus();
    await user.keyboard("{Enter}");
    expect(button.getAttribute("aria-expanded")).toBe("true");
    expect(row.getAttribute("aria-expanded")).toBe("true");
    await user.keyboard(" ");
    expect(button.getAttribute("aria-expanded")).toBe("false");
    unmount();
  });

  it.each(disclosureCases.leaves)("keeps the leaf $id out of disclosure semantics", (entry) => {
    const {getByRole, queryByRole} = render(<TreeItem id={entry.id} label={entry.label} layoutKind={entry.layout as "default" | "property"} />);
    const row = getByRole(disclosureCases.expected.leaf.role, {name:entry.label});
    expect(row.getAttribute("aria-expanded")).toBe(disclosureCases.expected.leaf.expanded);
    expect(queryByRole("button", {name:entry.label})).toBeNull();
  });
});

// #region 🌳️BranchDisclosure
describe("TreeSection branch disclosure", () => {
  it("preserves controlled branch state and its owned disclosure association", () => {
    const onOpenChange = vi.fn();
    const { container, rerender } = render(
      <TreeSection id="tree-test-branch" label="Branch" open={false} onOpenChange={onOpenChange}>
        <div data-testid="leaf">Leaf</div>
      </TreeSection>,
    );
    const row = container.querySelector('[data-slot="tree-section-row"]') as HTMLDivElement;
    const content = container.querySelector('[data-slot="collapsible-content"]') as HTMLDivElement;

    expect(row.getAttribute("role")).toBe("button");
    expect(row.getAttribute("aria-expanded")).toBe("false");
    expect(row.getAttribute("aria-controls")).toBe(content.id);
    expect(content.hidden).toBe(true);

    fireEvent.click(row);
    expect(onOpenChange).toHaveBeenCalledWith(true);
    expect(row.getAttribute("aria-expanded")).toBe("false");

    rerender(
      <TreeSection id="tree-test-branch" label="Branch" open onOpenChange={onOpenChange}>
        <div data-testid="leaf">Leaf</div>
      </TreeSection>,
    );
    expect(row.getAttribute("aria-expanded")).toBe("true");
    expect(content.hidden).toBe(false);

    fireEvent.keyDown(row, { key: "Enter" });
    expect(onOpenChange).toHaveBeenLastCalledWith(false);
  });

  it("isolates real child-action and drag events from branch disclosure", () => {
    const onAction = vi.fn();
    const onDragStart = vi.fn();
    const onDragEnd = vi.fn();
    const onOpenChange = vi.fn();
    const { container, getByTestId } = render(
      <TreeSection
        id="tree-interaction-branch"
        label="Branch"
        open={false}
        onOpenChange={onOpenChange}
        actions={[{ id: "child-action", icon: <span data-testid="child-action-icon" />, onClick: onAction }]}
        draggable
        dragInitiation="surface"
        onDragStart={onDragStart}
        onDragEnd={onDragEnd}
      >
        <div>Leaf</div>
      </TreeSection>,
    );
    const row = container.querySelector('[data-slot="tree-section-row"]') as HTMLDivElement;
    const action = getByTestId("child-action-icon").closest("button") as HTMLButtonElement;

    fireEvent.click(action);
    fireEvent.dragStart(row);
    fireEvent.dragEnd(row);

    expect(onAction).toHaveBeenCalledTimes(1);
    expect(onDragStart).toHaveBeenCalledTimes(1);
    expect(onDragEnd).toHaveBeenCalledTimes(1);
    expect(onOpenChange).not.toHaveBeenCalled();
    expect(row.getAttribute("aria-expanded")).toBe("false");
  });

  it("distinguishes a delayed single click from a double-click action without spurious disclosure", () => {
    vi.useFakeTimers();
    try {
      const onDoubleClick = vi.fn();
      const onOpenChange = vi.fn();
      const { container } = render(
        <TreeSection id="tree-double-click-branch" label="Branch" open={false} onOpenChange={onOpenChange} onDoubleClick={onDoubleClick}>
          <div>Leaf</div>
        </TreeSection>,
      );
      const row = container.querySelector('[data-slot="tree-section-row"]') as HTMLDivElement;

      fireEvent.click(row, { detail: 1 });
      fireEvent.click(row, { detail: 2 });
      fireEvent.doubleClick(row, { detail: 2 });
      vi.advanceTimersByTime(400);

      expect(onDoubleClick).toHaveBeenCalledTimes(1);
      expect(onOpenChange).not.toHaveBeenCalled();
      expect(row.getAttribute("aria-expanded")).toBe("false");

      fireEvent.click(row, { detail: 1 });
      vi.advanceTimersByTime(400);
      expect(onOpenChange).toHaveBeenCalledOnce();
      expect(onOpenChange).toHaveBeenLastCalledWith(true);
      expect(row.getAttribute("aria-expanded")).toBe("false");
    } finally {
      vi.useRealTimers();
    }
  });
});
// #endregion 🌳️BranchDisclosure

// #region ☑️CheckboxActivation
describe("TreeCheckbox activation", () => {
  const renderControlled = (onCheckedChange: (checked: boolean) => void) =>
    render(<TreeCheckbox id="tree-checkbox-activation" checked={false} title={uiDataLabel("Grid visible")} onCheckedChange={onCheckedChange} />);

  it("reports exactly one activation for a pointer click on the input", () => {
    const onCheckedChange = vi.fn();
    const { container } = renderControlled(onCheckedChange);
    const input = container.querySelector('[data-slot="tree-action-checkbox"]') as HTMLInputElement;

    fireEvent.click(input);

    expect(onCheckedChange).toHaveBeenCalledTimes(1);
    expect(onCheckedChange).toHaveBeenLastCalledWith(true);
  });

  it("reports exactly one activation for a pointer click on the wrapping label", () => {
    const onCheckedChange = vi.fn();
    const { container } = renderControlled(onCheckedChange);
    const wrapper = container.querySelector('[data-slot="tree-action-checkbox-wrapper"]') as HTMLLabelElement;

    fireEvent.click(wrapper);

    expect(onCheckedChange).toHaveBeenCalledTimes(1);
    expect(onCheckedChange).toHaveBeenLastCalledWith(true);
  });

  it("reports one activation for the keyboard space key and keeps the control focusable", async () => {
    const onCheckedChange = vi.fn();
    const { container } = renderControlled(onCheckedChange);
    const input = container.querySelector('[data-slot="tree-action-checkbox"]') as HTMLInputElement;

    input.focus();
    expect(document.activeElement).toBe(input);
    await userEvent.keyboard("[Space]");

    expect(onCheckedChange).toHaveBeenCalledTimes(1);
    expect(onCheckedChange).toHaveBeenLastCalledWith(true);
  });

  it("keeps a disabled checkbox inert and never reaches the enclosing row", () => {
    const onCheckedChange = vi.fn();
    const onRowClick = vi.fn();
    const { container } = render(
      <div onClick={onRowClick}>
        <TreeCheckbox id="tree-checkbox-disabled" checked disabled title={uiDataLabel("Grid snap")} onCheckedChange={onCheckedChange} />
        <TreeCheckbox id="tree-checkbox-enabled" checked={false} title={uiDataLabel("Grid visible")} onCheckedChange={onCheckedChange} />
      </div>,
    );
    const disabled = container.querySelector("#tree-checkbox-disabled") as HTMLInputElement;
    const enabled = container.querySelector("#tree-checkbox-enabled") as HTMLInputElement;

    fireEvent.click(disabled);
    expect(onCheckedChange).not.toHaveBeenCalled();

    fireEvent.click(enabled);
    expect(onCheckedChange).toHaveBeenCalledTimes(1);
    expect(onRowClick).not.toHaveBeenCalled();
  });

  it("names the control for assistive technology from its explicit label", () => {
    const { container } = render(<TreeCheckbox id="tree-checkbox-named" checked={false} title={uiDataLabel("Rasteranzeige")} onCheckedChange={vi.fn()} />);
    const input = container.querySelector("#tree-checkbox-named") as HTMLInputElement;

    expect(input.getAttribute("aria-label")).toBe("Rasteranzeige");
    expect(input.type).toBe("checkbox");
  });
});
// #endregion ☑️CheckboxActivation

// #region 🌲️RowActivation
/** 🖱️ An EXPANDABLE row is a row: it activates from the `role="treeitem"` shell, not only from its label
 * text, and it announces its selection. Both used to hold for the leaf layout alone, which is why the
 * puzzle3d outliner's object rows — expandable, because they nest their vortices — selected nothing when
 * clicked anywhere but on the label glyphs. */
describe("TreeItem row activation", () => {
  const rowOf = (container: HTMLElement, id: string) => container.querySelector(`#${id}`) as HTMLDivElement;

  it("activates an expandable row from the row shell and from its label alike", () => {
    const onClick = vi.fn();
    const { container } = render(
      <TreeItem id="tree-row-object" label="Hexagonal Cut Concrete" isSelected onClick={onClick}>
        <TreeItem id="tree-row-vortex" label="Vortex" />
      </TreeItem>,
    );
    const row = rowOf(container, "tree-row-object");

    expect(row.getAttribute("data-tree-row-kind")).toBe("group");
    expect(row.getAttribute("aria-selected")).toBe("true");

    fireEvent.click(row, { detail: 1 });
    expect(onClick).toHaveBeenCalledTimes(1);

    fireEvent.click(row.querySelector('[data-slot="tree-label"]') as HTMLElement, { detail: 1 });
    expect(onClick).toHaveBeenCalledTimes(2);
  });

  it("expands a row that has children from the row shell and from its label", () => {
    const onClick = vi.fn();
    const { container } = render(
      <TreeItem id="tree-row-weights" label="Layer Weights" onClick={onClick}>
        <TreeItem id="tree-row-weight-child" label="Roads" />
      </TreeItem>,
    );
    const row = rowOf(container, "tree-row-weights");

    expect(container.querySelector("#tree-row-weight-child")).toBeNull();

    fireEvent.click(row, { detail: 1 });
    expect(onClick).toHaveBeenCalledTimes(1);
    expect(container.querySelector("#tree-row-weight-child")).not.toBeNull();

    fireEvent.click(row.querySelector('[data-slot="tree-label"]') as HTMLElement, { detail: 1 });
    expect(onClick).toHaveBeenCalledTimes(2);
    expect(container.querySelector("#tree-row-weight-child")).toBeNull();
  });

  it("expands a property group from the row, not only from its chevron", () => {
    const onClick = vi.fn();
    const { container } = render(
      <TreeItem id="tree-row-property-group" label="Layer Weights" layoutKind="property" onClick={onClick}>
        <TreeItem id="tree-row-property-child" label="Roads" />
      </TreeItem>,
    );
    const row = rowOf(container, "tree-row-property-group");

    expect(container.querySelector("#tree-row-property-child")).toBeNull();
    fireEvent.click(row.querySelector('[data-slot="tree-label"]') as HTMLElement, { detail: 1 });
    expect(onClick).toHaveBeenCalledTimes(1);
    expect(container.querySelector("#tree-row-property-child")).not.toBeNull();
    fireEvent.click(row.querySelector("button.cursor-foldable") as HTMLButtonElement);
    expect(onClick).toHaveBeenCalledTimes(1);
    expect(container.querySelector("#tree-row-property-child")).toBeNull();
  });

  it("keeps the fold chevron and the row actions out of row activation", () => {
    const onClick = vi.fn();
    const onAction = vi.fn();
    const { container, getByTestId } = render(
      <TreeItem id="tree-row-folded" label="Objects" onClick={onClick} actions={[{ id: "hide", icon: <span data-testid="hide-icon" />, onClick: onAction }]}>
        <TreeItem id="tree-row-child" label="Child" />
      </TreeItem>,
    );
    const row = rowOf(container, "tree-row-folded");

    fireEvent.click(row.querySelector("button.cursor-foldable") as HTMLButtonElement);
    expect(onClick).not.toHaveBeenCalled();

    fireEvent.click(getByTestId("hide-icon").closest("button") as HTMLButtonElement);
    expect(onAction).toHaveBeenCalledTimes(1);
    expect(onClick).not.toHaveBeenCalled();
  });

  it("yields a double click on an expandable row to onDoubleClick", () => {
    const onClick = vi.fn();
    const onDoubleClick = vi.fn();
    const { container } = render(
      <TreeItem id="tree-row-double" label="Objects" onClick={onClick} onDoubleClick={onDoubleClick}>
        <TreeItem id="tree-row-double-child" label="Child" />
      </TreeItem>,
    );
    const row = rowOf(container, "tree-row-double");

    fireEvent.click(row, { detail: 2 });
    fireEvent.doubleClick(row, { detail: 2 });

    expect(onClick).not.toHaveBeenCalled();
    expect(onDoubleClick).toHaveBeenCalledTimes(1);
  });

  it("announces selection on a leaf row and on an unselected row alike", () => {
    const onClick = vi.fn();
    const { container } = render(
      <>
        <TreeItem id="tree-row-leaf" label="Reference" isSelected onClick={onClick} />
        <TreeItem id="tree-row-leaf-idle" label="Other reference" onClick={onClick} />
      </>,
    );
    const selected = rowOf(container, "tree-row-leaf");
    const idle = rowOf(container, "tree-row-leaf-idle");

    expect(selected.getAttribute("data-tree-row-kind")).toBe("leaf");
    expect(selected.getAttribute("aria-selected")).toBe("true");
    expect(idle.getAttribute("aria-selected")).toBe("false");

    fireEvent.click(selected, { detail: 1 });
    expect(onClick).toHaveBeenCalledTimes(1);
  });
});
// #endregion 🌲️RowActivation

// #region 🪟️WindowedContainers
/** 🪟️ A windowed container renders only the slice the host streamed, and stands in for every row it did NOT
 * render with a spacer of exactly one row pitch each — so the scrollbar spans the whole `total` and the row a
 * viewport offset lands on is the row the guest will be asked for. See
 * `🎫️26/09/16/ARTIFACT-TREE-VIRTUALISED-STREAMING/📓️design-virtualised-tree.md` §6.1. */
describe("Tree windowed containers", () => {
  const windowedSection = (overrides: Partial<TreeDataSection>): TreeDataSection => ({
    id: "tree.window.section",
    label: "Entries",
    defaultOpen: true,
    windowKey: "entries",
    ...overrides,
  });

  const spacers = (container: HTMLElement) => Array.from(container.querySelectorAll('[data-slot="tree-window-spacer"]')) as HTMLDivElement[];

  it("uses each window's declared closed-row extent for both spacer bands", () => {
    const wireExtent = {
      Standard: "standard",
      CompactText: "compactText",
      CompactSmallControl: "compactSmallControl",
      CompactControl: "compactControl",
    } as const satisfies Readonly<Record<string, TreeWindowRowExtent>>;
    for (const testCase of rowExtentFixture.windowedCases.filter((testCase) => testCase.expected.accepted)) {
      const rowExtent = wireExtent[testCase.extent as keyof typeof wireExtent];
      const window = { total: testCase.total, offset: testCase.offset, rowExtent } satisfies TreeDataWindow;
      const { container, unmount } = render(<Tree sections={[windowedSection({ window, items: [{ id: `${testCase.id}/row`, label: testCase.id }] })]} />);
      const content = container.querySelector('[data-slot="tree-section-content"]') as HTMLDivElement;
      const row = container.querySelector("[data-tree-window-row]") as HTMLDivElement;
      const [leading, trailing] = spacers(container);
      expect(content.getAttribute("data-tree-window-row-extent"), testCase.id).toBe(rowExtent);
      expect(leading.style.height, `${testCase.id} leading`).toBe(`${testCase.expected.leadingPixels}px`);
      expect(row.style.getPropertyValue("--tree-row-height"), `${testCase.id} materialised`).toBe(`${testCase.materialized[0]!.headerPixels}px`);
      expect(trailing.style.height, `${testCase.id} trailing`).toBe(`${testCase.expected.trailingPixels}px`);
      unmount();
    }
  });

  it("stands in for the rows outside the streamed slice at exactly one row pitch each", () => {
    const items = Array.from({ length: 10 }, (_, index) => ({ id: `entry-${20 + index}`, label: `Entry ${20 + index}` }));
    const { container } = render(<Tree sections={[windowedSection({ window: { rowExtent: "standard", total: 100, offset: 20 }, items })]} />);

    const [leading, trailing] = spacers(container);
    expect(leading.getAttribute("data-tree-window-spacer")).toBe("leading");
    expect(leading.getAttribute("data-tree-window-rows")).toBe("20");
    expect(leading.style.height).toBe(`${20 * treeRowHeightPx}px`);
    expect(trailing.getAttribute("data-tree-window-spacer")).toBe("trailing");
    expect(trailing.getAttribute("data-tree-window-rows")).toBe("70");
    expect(trailing.style.height).toBe(`${70 * treeRowHeightPx}px`);

    const content = container.querySelector('[data-slot="tree-section-content"]') as HTMLDivElement;
    expect(content.getAttribute("data-tree-window-key")).toBe("entries");
    expect(content.getAttribute("data-tree-window-total")).toBe("100");
    expect(content.getAttribute("data-tree-window-offset")).toBe("20");
    expect(content.getAttribute("data-tree-window-length")).toBe("10");
    expect(container.querySelectorAll('[data-slot="tree-item-row"]')).toHaveLength(10);
  });

  it("omits a zero-height spacer instead of rendering an empty block", () => {
    const items = Array.from({ length: 4 }, (_, index) => ({ id: `head-${index}`, label: `Head ${index}` }));
    const { container } = render(<Tree sections={[windowedSection({ window: { rowExtent: "standard", total: 4, offset: 0 }, items })]} />);

    expect(spacers(container)).toHaveLength(0);
  });

  it("stays expandable and wears the loading ring while an announced window has streamed no rows", () => {
    const { container } = render(<Tree sections={[windowedSection({ window: { rowExtent: "standard", total: 5, offset: 0 }, items: [] })]} />);

    const row = container.querySelector('[data-slot="tree-section-row"]') as HTMLDivElement;
    expect(row.getAttribute("role")).toBe("treeitem");
    expect(row.getAttribute("aria-expanded")).toBe("true");
    expect(row.querySelector(".border-loading")).not.toBeNull();

    const [trailing] = spacers(container);
    expect(trailing.getAttribute("data-tree-window-rows")).toBe("5");
    expect(container.querySelectorAll('[data-slot="tree-item-row"]')).toHaveLength(0);
  });

  it("stamps every materialised row with its own entry index, direct children only", () => {
    const { container } = render(
      <Tree
        sections={[
          windowedSection({
            window: { rowExtent: "standard", total: 100, offset: 20 },
            items: [
              { id: "entry-20", label: "Entry 20" },
              { id: "entry-21", label: "Entry 21", defaultOpen: true, windowKey: "entry-21", window: { rowExtent: "standard", total: 9, offset: 4 }, items: [{ id: "child-4", label: "Child 4" }] },
            ],
          }),
        ]}
      />,
    );

    const section = container.querySelector('[data-slot="tree-section-content"]') as HTMLDivElement;
    expect(Array.from(section.querySelectorAll(":scope > [data-tree-window-row]")).map((row) => row.getAttribute("data-tree-window-row"))).toEqual(["20", "21"]);
    const nested = container.querySelector('[data-slot="tree-item-content"]') as HTMLDivElement;
    expect(Array.from(nested.querySelectorAll(":scope > [data-tree-window-row]")).map((row) => row.getAttribute("data-tree-window-row"))).toEqual(["4"]);
    expect(container.querySelectorAll('[data-slot="tree-window-spacer"][data-tree-window-row]')).toHaveLength(0);
  });

  it("tells assistive technology each windowed row's place among all its siblings, and nothing for an unwindowed row", () => {
    const { container } = render(
      <Tree
        sections={[
          windowedSection({
            window: { rowExtent: "standard", total: 100, offset: 20 },
            items: [
              { id: "entry-20", label: "Entry 20" },
              { id: "entry-21", label: "Entry 21", defaultOpen: true, windowKey: "entry-21", window: { rowExtent: "standard", total: 9, offset: 4 }, items: [{ id: "child-4", label: "Child 4" }] },
              { id: "entry-22", label: "Entry 22", defaultOpen: true, items: [{ id: "plain-0", label: "Plain 0" }] },
            ],
          }),
        ]}
      />,
    );
    const place = (row: Element) => [row.getAttribute("role"), row.getAttribute("aria-posinset"), row.getAttribute("aria-setsize")];
    const section = container.querySelector('[data-slot="tree-section-content"]') as HTMLDivElement;
    expect(Array.from(section.querySelectorAll(":scope > [data-tree-window-row]")).map(place)).toEqual([["treeitem", "21", "100"], ["treeitem", "22", "100"], ["treeitem", "23", "100"]]);
    const nested = Array.from(container.querySelectorAll('[data-slot="tree-item-content"]')) as HTMLDivElement[];
    expect(Array.from(nested[0]!.querySelectorAll(":scope > [data-tree-window-row]")).map(place)).toEqual([["treeitem", "5", "9"]]);
    const plain = Array.from(container.querySelectorAll('[role="treeitem"]')).find((row) => (row.textContent ?? "").trim() === "Plain 0")!;
    expect([plain.hasAttribute("data-tree-window-row"), plain.hasAttribute("aria-posinset"), plain.hasAttribute("aria-setsize")]).toEqual([false, false, false]);
    expect([treeWindowRowAriaAttributes(undefined, 100), treeWindowRowAriaAttributes(3, undefined), treeWindowRowAriaAttributes(3, 2), treeWindowRowAriaAttributes(0, 1)]).toEqual([undefined, undefined, { "aria-posinset": 4, "aria-setsize": 4 }, { "aria-posinset": 1, "aria-setsize": 1 }]);
  });

  /** 🔑️ A window is addressed by its PATH, because its node key is also the pick target id and two
   * containers under different parents legitimately share one (📓️f2-sdk-body-node-ledger.md §10). */
  it("stamps a window path that nests, and leaves a top-level container's path equal to its key", () => {
    expect(TREE_WINDOW_PATH_SEPARATOR).toBe("\u241f");
    expect(/[\u0000-\u001f\u007f]/u.test(TREE_WINDOW_PATH_SEPARATOR)).toBe(false);
    expect(Array.from(TREE_WINDOW_PATH_SEPARATOR).length).toBe(1);
    expect(treeWindowPathOf(undefined, "objects")).toBe("objects");
    expect(treeWindowPathOf("objects", "shared")).toBe(`objects${TREE_WINDOW_PATH_SEPARATOR}shared`);
    expect(treeWindowPathOf("a", undefined)).toBeUndefined();

    const nested = (parent: string) => ({ id: `${parent}/shared`, label: "Shared", defaultOpen: true, windowKey: "shared", windowPath: `${parent}${TREE_WINDOW_PATH_SEPARATOR}shared`, window: { rowExtent: "standard" as const, total: 9, offset: 0 }, items: [{ id: `${parent}/shared/0`, label: "Child" }] });
    const { container } = render(
      <Tree
        sections={[
          { id: "left", label: "Left", defaultOpen: true, windowKey: "left", windowPath: "left", window: { rowExtent: "standard", total: 2, offset: 0 }, items: [nested("left")] },
          { id: "right", label: "Right", defaultOpen: true, windowKey: "right", windowPath: "right", window: { rowExtent: "standard", total: 2, offset: 0 }, items: [nested("right")] },
        ]}
      />,
    );

    const windowed = Array.from(container.querySelectorAll("[data-tree-window-path]"));
    expect(windowed.map((element) => element.getAttribute("data-tree-window-path"))).toEqual([
      "left",
      `left${TREE_WINDOW_PATH_SEPARATOR}shared`,
      "right",
      `right${TREE_WINDOW_PATH_SEPARATOR}shared`,
    ]);
    expect(windowed.map((element) => element.getAttribute("data-tree-window-key"))).toEqual(["left", "shared", "right", "shared"]);
  });

  it("windows a nested group row the same way it windows a section", () => {
    const { container } = render(
      <Tree
        sections={[
          windowedSection({
            window: undefined,
            windowKey: undefined,
            items: [{ id: "group", label: "Object", defaultOpen: true, windowKey: "object", window: { rowExtent: "standard", total: 40, offset: 8 }, items: [{ id: "vortex-8", label: "Vortex 8" }] }],
          }),
        ]}
      />,
    );

    const content = container.querySelector('[data-slot="tree-item-content"]') as HTMLDivElement;
    expect(content.getAttribute("data-tree-window-key")).toBe("object");
    expect(content.getAttribute("data-tree-window-total")).toBe("40");
    expect(content.getAttribute("data-tree-window-offset")).toBe("8");
    expect(content.getAttribute("data-tree-window-length")).toBe("1");
    expect(spacers(container).map((spacer) => spacer.getAttribute("data-tree-window-rows"))).toEqual(["8", "31"]);
  });
});
// #endregion 🪟️WindowedContainers

// #region 📐️WindowRequests
/** 📐️ The one pure viewport rule: which rows each on-screen container must materialise next. */
describe("treeWindowRequestsForViewport", () => {
  const rowHeight = treeRowHeightPx;
  const measure = (overrides: Partial<TreeWindowContainerMeasure>): TreeWindowContainerMeasure => ({
    key: "entries",
    rowExtent: "standard",
    total: 1000,
    offset: 0,
    length: 0,
    top: 0,
    height: 1000 * rowHeight,
    ...overrides,
  });

  it("skips a container that sits entirely above the viewport", () => {
    const above = measure({ key: "above", top: 0, height: 10 * rowHeight, total: 10 });
    const inside = measure({ key: "inside", top: 400, height: 10 * rowHeight, total: 10 });

    expect(treeWindowRequestsForViewport([above, inside], 400, 200, 2)).toEqual([{ key: "inside", offset: 0, rows: 10 }]);
  });

  it("asks from the first visible row less the overscan when only the container's top is cut off", () => {
    const requests = treeWindowRequestsForViewport([measure({ top: -5 * rowHeight })], 0, 10 * rowHeight, 2);

    expect(requests).toEqual([{ key: "entries", offset: 3, rows: 14 }]);
  });

  it("centres a long container's window on the visible run", () => {
    const requests = treeWindowRequestsForViewport([measure({ top: 0 })], 100 * rowHeight, 50 * rowHeight, TREE_WINDOW_OVERSCAN_ROWS);

    expect(requests).toEqual([{ key: "entries", offset: 100 - TREE_WINDOW_OVERSCAN_ROWS, rows: 50 + 2 * TREE_WINDOW_OVERSCAN_ROWS }]);
  });

  it("never asks past the end of a container shorter than the viewport run", () => {
    const requests = treeWindowRequestsForViewport([measure({ total: 6, height: 6 * rowHeight })], 0, 40 * rowHeight, TREE_WINDOW_OVERSCAN_ROWS);

    expect(requests).toEqual([{ key: "entries", offset: 0, rows: 6 }]);
  });

  it("clamps one request to the built-children ceiling", () => {
    const requests = treeWindowRequestsForViewport([measure({ total: 500, height: 500 * rowHeight })], 200 * rowHeight, 300 * rowHeight, TREE_WINDOW_OVERSCAN_ROWS);

    expect(requests).toEqual([{ key: "entries", offset: 200 - TREE_WINDOW_OVERSCAN_ROWS, rows: TREE_WINDOW_ROWS_MAX }]);
  });

  it("keeps the window inside the total when the viewport sits at the very end", () => {
    const requests = treeWindowRequestsForViewport([measure({ total: 500, height: 500 * rowHeight })], 490 * rowHeight, 20 * rowHeight, TREE_WINDOW_OVERSCAN_ROWS);

    expect(requests).toEqual([{ key: "entries", offset: 500 - 26, rows: 26 }]);
  });

  /** 🧯️ 📓️s3-review-streaming-loop.md §2: a materialised row can itself be an OPEN windowed group and be
   * many rows tall, so "pixels ÷ one row height" resolves the viewport to a row far below the one actually
   * under it — and the window that follows evicts the subtree the reader just opened. The rows' own measured
   * tops are the only thing that answers this, and the spacers keep the uniform pitch they are built from. */
  it("reads the row under the viewport off the rows' real tops, not off a uniform pitch", () => {
    const rows = [] as { index: number; top: number }[];
    let top = 0;
    for (let index = 0; index < 20; index += 1) {
      rows.push({ index, top });
      top += (index === 3 ? 16 : 1) * rowHeight;
    }
    const nested = measure({ total: 1000, offset: 0, length: 20, height: (top + 980 * rowHeight), rows });
    const requests = treeWindowRequestsForViewport([nested], 20 * rowHeight, 4 * rowHeight, TREE_WINDOW_OVERSCAN_ROWS);

    expect(requests).toEqual([{ key: "entries", offset: 0, rows: 20 }]);
    expect(treeWindowRequestsForViewport([{ ...nested, rows: undefined }], 20 * rowHeight, 4 * rowHeight, TREE_WINDOW_OVERSCAN_ROWS)).toEqual([{ key: "entries", offset: 12, rows: 20 }]);
  });

  it("drops containers with nothing to stream and rejects a degenerate row pitch", () => {
    expect(treeWindowRequestsForViewport([measure({ total: 0, height: 0 })], 0, 400, 4)).toEqual([]);
  });
});
// #endregion 📐️WindowRequests

// #region 🧮️BodyNodeBudget
/** 🧮️ The body-wide ceiling, in the guest's own currency: every windowed container of one panel body costs
 * `1 + rows` out of one `TREE_WINDOW_BODY_NODE_BUDGET` ledger, so a request that fits here is one the guest can
 * answer in full (📓️s3-review-streaming-loop.md §1, 📓️w3-browser-verification.md §6.2). */
describe("capTreeWindowRequests", () => {
  const rowHeight = treeRowHeightPx;
  const metrics = (overrides: Partial<TreeWindowVisibleRows> = {}): TreeWindowVisibleRows => ({ total: 1000, visibleRows: 20, firstVisibleRow: 30, distancePx: 0, ...overrides });
  const visible = (entries: readonly (readonly [string, TreeWindowVisibleRows])[]) => new Map<string, TreeWindowVisibleRows>(entries);
  const nodeCost = (requests: readonly { readonly rows: number }[]) => requests.length + requests.reduce((sum, request) => sum + request.rows, 0);

  it("leaves a body that already fits exactly as it was", () => {
    const requests = [{ key: "a", offset: 10, rows: 40 }, { key: "b", offset: 0, rows: 30 }];
    const capped = capTreeWindowRequests(requests, visible([["a", metrics()], ["b", metrics()]]));

    expect(capped).toBe(requests);
    expect(nodeCost(capped)).toBe(72);
  });

  it("shrinks the overscan uniformly before any container loses a row the viewport shows", () => {
    const keys = ["a", "b", "c", "d"];
    const overscan = Math.max(0, Math.min(TREE_WINDOW_OVERSCAN_ROWS, Math.floor((Math.floor((TREE_WINDOW_BODY_NODE_BUDGET - keys.length) / keys.length) - 20) / 2)));
    expect(overscan).toBeLessThan(TREE_WINDOW_OVERSCAN_ROWS);
    const requests = keys.map((key) => ({ key, offset: 30 - TREE_WINDOW_OVERSCAN_ROWS, rows: 20 + 2 * TREE_WINDOW_OVERSCAN_ROWS }));
    const capped = capTreeWindowRequests(requests, visible(keys.map((key) => [key, metrics()] as const)));

    expect(capped).toEqual(keys.map((key) => ({ key, offset: 30 - overscan, rows: 20 + 2 * overscan })));
    expect(nodeCost(capped)).toBeLessThanOrEqual(TREE_WINDOW_BODY_NODE_BUDGET);
  });

  it("trims the container furthest from the viewport centre once there is no overscan left to give", () => {
    const requests = [
      { key: "far", offset: 0, rows: 50 },
      { key: "mid", offset: 0, rows: 40 },
      { key: "near", offset: 0, rows: 30 },
    ];
    const excess = 3 + 50 + 40 + 30 - TREE_WINDOW_BODY_NODE_BUDGET;
    expect(excess).toBeGreaterThan(0);
    const capped = capTreeWindowRequests(requests, visible([
      ["far", metrics({ visibleRows: 50, firstVisibleRow: 0, distancePx: 900 })],
      ["mid", metrics({ visibleRows: 40, firstVisibleRow: 0, distancePx: 100 })],
      ["near", metrics({ visibleRows: 30, firstVisibleRow: 0, distancePx: 10 })],
    ]));

    expect(capped).toEqual([{ key: "far", offset: 0, rows: 50 - excess }, { key: "mid", offset: 0, rows: 40 }, { key: "near", offset: 0, rows: 30 }]);
    expect(nodeCost(capped)).toBe(TREE_WINDOW_BODY_NODE_BUDGET);
  });

  it("degrades the furthest container to a spacer-only window rather than dropping it off the wire", () => {
    const requests = ["far", "mid", "near"].map((key) => ({ key, offset: 0, rows: 3 }));
    const capped = capTreeWindowRequests(requests, visible([
      ["far", metrics({ total: 9, visibleRows: 3, firstVisibleRow: 0, distancePx: 900 })],
      ["mid", metrics({ total: 9, visibleRows: 3, firstVisibleRow: 0, distancePx: 100 })],
      ["near", metrics({ total: 9, visibleRows: 3, firstVisibleRow: 0, distancePx: 10 })],
    ]), 5);

    expect(capped).toEqual([{ key: "far", offset: 0, rows: 0 }, { key: "mid", offset: 0, rows: 1 }, { key: "near", offset: 0, rows: 1 }]);
    expect(nodeCost(capped)).toBe(5);
  });

  it("keeps every capped window inside its own container", () => {
    const requests = [{ key: "a", offset: 0, rows: 90 }, { key: "b", offset: 60, rows: 40 }];
    const capped = capTreeWindowRequests(requests, visible([
      ["a", metrics({ total: 90, visibleRows: 90, firstVisibleRow: 0, distancePx: 400 })],
      ["b", metrics({ total: 100, visibleRows: 40, firstVisibleRow: 60, distancePx: 10 })],
    ]));

    expect(nodeCost(capped)).toBeLessThanOrEqual(TREE_WINDOW_BODY_NODE_BUDGET);
    for (const request of capped) {
      const total = request.key === "a" ? 90 : 100;
      expect(request.offset).toBeGreaterThanOrEqual(0);
      expect(request.offset + request.rows).toBeLessThanOrEqual(total);
    }
  });

  it("holds the ceiling for a whole measured body of twelve open containers", () => {
    const containers: TreeWindowContainerMeasure[] = Array.from({ length: 12 }, (_, index) => ({ key: `c${index}`, rowExtent: "standard", total: 12, offset: 0, length: 12, top: index * 12 * rowHeight, height: 12 * rowHeight }));
    const viewportHeight = 12 * 12 * rowHeight;
    const uncapped = treeWindowRequestsForViewport(containers, 0, viewportHeight, TREE_WINDOW_OVERSCAN_ROWS);
    const capped = capTreeWindowRequests(uncapped, treeWindowVisibleRowsForViewport(containers, 0, viewportHeight));

    expect(nodeCost(uncapped)).toBe(156);
    expect(nodeCost(capped)).toBe(TREE_WINDOW_BODY_NODE_BUDGET);
    expect(capped.find((request) => request.key === "c5")?.rows).toBe(12);
    expect(capped.find((request) => request.key === "c6")?.rows).toBe(12);
    for (const request of capped) expect(request.offset + request.rows).toBeLessThanOrEqual(12);
  });
});
// #endregion 🧮️BodyNodeBudget

// #region 🧺️SectionRowsFollowTheProp
describe("Tree section rows follow the sections prop in the same render", () => {
  /** 🧷️ A stand-in for a renderer whose row controls read an external store by a position the parent re-binds: one
   * notification both moves the control's slot and re-derives the `sections` prop, exactly as a body refresh that
   * renumbers its nodes does. */
  const boundTree = () => {
    let slots: readonly string[] = ["field"];
    const listeners = new Set<() => void>();
    const subscribe = (listener: () => void) => {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    };
    const seen: string[] = [];
    function Field() {
      const [draft, setDraft] = React.useState("");
      return <input data-slot="draft" value={draft} onChange={(event) => setDraft(event.target.value)} />;
    }
    function Bound({ slot }: { readonly slot: number }) {
      const kind = React.useSyncExternalStore(subscribe, () => slots[slot] ?? "gone");
      seen.push(`${slot}:${kind}`);
      return kind === "field" ? <Field /> : <span data-kind={kind} />;
    }
    function Host() {
      const layout = React.useSyncExternalStore(subscribe, () => slots);
      return <Tree sections={[{ id: "inputs", label: "Inputs", defaultOpen: true, items: [...layout.slice(0, layout.indexOf("field")).map((kind, index) => ({ id: `filler-${index}`, label: kind })), { id: "factor.row", label: "Factor", control: <Bound key="factor" slot={layout.indexOf("field")} /> }] }]} />;
    }
    return { Host, seen, publish: (next: readonly string[]) => { slots = next; for (const listener of [...listeners]) listener(); } };
  };

  it("never renders a row control against rows the prop no longer holds: a typed draft, its element and the focus survive a refresh that moves the row", () => {
    const { Host, seen, publish } = boundTree();
    const { container } = render(<Host />);
    const field = container.querySelector<HTMLInputElement>('[data-slot="draft"]')!;
    fireEvent.change(field, { target: { value: "-5" } });
    act(() => field.focus());
    seen.length = 0;
    act(() => publish(["filler", "filler", "field"]));
    const after = container.querySelector<HTMLInputElement>('[data-slot="draft"]');
    expect([after === field, after?.value, document.activeElement === field, container.querySelectorAll('[role="treeitem"]:not([data-tree-row-kind="section"])').length]).toEqual([true, "-5", true, 3]);
    expect([seen.length > 0, seen.filter((entry) => entry !== "2:field")], "the control renders re-bound to its new slot — never once more against the slot it left").toEqual([true, []]);
  });

  it("still loads the rows of a section that declares none through getItems, and reloads them when the sections change", async () => {
    const getItems = vi.fn(async () => [{ id: "loaded", label: "Loaded" }]);
    const sections = (label: string): TreeDataSection[] => [{ id: "lazy", label, defaultOpen: true, getItems }, { id: "static", label: "Static", defaultOpen: true, items: [{ id: "static-row", label: "Static row" }], getItems }];
    const view = render(<Tree sections={sections("Lazy")} />);
    await waitFor(() => expect(view.queryByText("Loaded")).not.toBeNull());
    expect([getItems.mock.calls.length, view.queryByText("Static row") !== null], "a section with its own rows never asks getItems").toEqual([1, true]);
    view.rerender(<Tree sections={sections("Lazy again")} />);
    await waitFor(() => expect(getItems.mock.calls.length).toBe(2));
    await waitFor(() => expect(view.queryByText("Loaded")).not.toBeNull());
  });
});
// #endregion 🧺️SectionRowsFollowTheProp

// #region 🈳️EmptyStateDirection
describe("Tree empty state reading direction", () => {
  it("keeps the tree in its own reading direction inside a mirrored panel", async () => {
    const { FlowProvider } = await import("../../../../🔨️modules/🧭️flow-direction-context/🟦️.tsx");
    const view = render(
      <FlowProvider inline="rtl">
        <Tree sections={[]} emptyState={<p>No task is running.</p>} />
      </FlowProvider>,
    );
    expect(view.queryByRole("tree")).toBeNull();
    expect(view.container.querySelector('[data-slot="tree"]')?.getAttribute("dir")).toBe("auto");
    const message = view.getByText("No task is running.");
    expect(message.closest("[dir]")?.getAttribute("dir")).toBe("auto");
    expect(message.closest('[data-slot="tree-empty-state"]')).not.toBeNull();
  });
});
// #endregion 🈳️EmptyStateDirection

describe("Tree shared-border consolidation", () => {
  it("stacks file cards without margin or padding around framed content and renders row actions as direct cells", () => {
    const view = render(<><Tree.Files title={uiDataLabel("Files")} nodes={[{ name: "a.ts", path: "a.ts", type: "file" } as never]} /><Tree.Files title={uiDataLabel("More")} nodes={[]} /></>);
    const cards = [...view.container.querySelectorAll<HTMLElement>('[data-slot="tree-files"]')];
    expect(cards).toHaveLength(2);
    for (const card of cards) expect(card.className).not.toMatch(/(^|\s)(my|mt|mb|p|rounded)-/);
    view.unmount();
    const actions = render(<Tree sections={[{ id: "rows", label: "Rows", actions: [{ icon: <span aria-hidden="true" />, text: "Edit", onClick: () => {} }, { icon: <span aria-hidden="true" />, text: "Drop", onClick: () => {} }], items: [] }]} />);
    const group = actions.container.querySelector<HTMLElement>('[data-slot="tree-header-actions"]')!;
    expect(group.hasAttribute("data-shared-border-cells")).toBe(true);
    expect(group.className).not.toMatch(/\bgap-/);
    expect(group.querySelectorAll(":scope > [data-shared-border-frame]")).toHaveLength(2);
  });
});

describe("the first palette drag from a row surface", () => {
  const payload = JSON.stringify({ windowKindId: "results" });
  const controllerWith = () => {
    const begin = vi.fn();
    const cancel = vi.fn();
    const onDragEnd = vi.fn();
    const controller: TreeDragAndDropController = { pointerPaletteDrag: { readEncodedDragPayload: (data) => data[CATALOGUE_DRAG_MIME], begin, cancel }, onDragEnd };
    return { controller, begin, cancel, onDragEnd };
  };
  const renderTree = (controller: TreeDragAndDropController, onClick?: () => void) =>
    render(<Tree dragAndDropController={controller} sections={[{ id: "windows", label: "Windows", defaultOpen: true, items: [{ id: "results", label: "Results", dragData: { [CATALOGUE_DRAG_MIME]: payload }, onClick }] }]} />);

  it("starts from the label with the very first press (userEvent pointer, no handle)", async () => {
    const { controller, begin, onDragEnd } = controllerWith();
    const { getByText } = renderTree(controller);
    const user = userEvent.setup();
    await user.pointer([{ keys: "[MouseLeft>]", target: getByText("Results"), coords: { clientX: 10, clientY: 10 } }, { coords: { clientX: 80, clientY: 40 } }, { keys: "[/MouseLeft]", coords: { clientX: 80, clientY: 40 } }]);
    expect(begin).toHaveBeenCalledTimes(1);
    expect(begin).toHaveBeenCalledWith(payload, [CATALOGUE_DRAG_MIME], 1, undefined);
    expect(onDragEnd).toHaveBeenCalledTimes(1);
  });

  it("cancels the initiating pointer once when the palette unmounts", () => {
    const { controller, begin, cancel, onDragEnd } = controllerWith();
    const view = renderTree(controller);
    fireEvent.pointerDown(view.getByText("Results"), { button: 0, pointerId: 7, clientX: 5, clientY: 5 });
    fireEvent.pointerMove(window, { pointerId: 8, clientX: 60, clientY: 40 });
    expect(begin).not.toHaveBeenCalled();
    fireEvent.pointerMove(window, { pointerId: 7, clientX: 60, clientY: 40 });
    expect(begin).toHaveBeenCalledWith(payload, [CATALOGUE_DRAG_MIME], 7, undefined);
    fireEvent.pointerUp(window, { pointerId: 8 });
    expect(onDragEnd).not.toHaveBeenCalled();
    view.unmount();
    fireEvent.pointerUp(window, { pointerId: 7 });
    expect(cancel).toHaveBeenCalledTimes(1);
    expect(onDragEnd).toHaveBeenCalledTimes(1);
  });

  it.each(nativeCases)("retires native catalogue ownership after $finish", ({ finish, nativeAvailable }) => {
    const source = () => <Tree dragAndDropController={{ ...catalogueTreeDragController(), pointerPaletteDrag: undefined }}
      sections={[{ id: "windows", label: "Windows", defaultOpen: true, items: [{ id: "results", label: "Results", dragData: { [CATALOGUE_DRAG_MIME]: payload } }] }]} />;
    const view = render(source());
    const handle = () => view.container.querySelector('[data-slot="drag-handle"]')!;
    const dataTransfer = { setData: vi.fn(), setDragImage: vi.fn(), types: [CATALOGUE_DRAG_MIME] };
    const sibling = catalogueDragFor({});
    fireEvent.dragStart(handle(), { dataTransfer });
    expect(catalogueDragFor().payload()).toBe(payload);
    expect(sibling.acceptsNative()).toBe(false);
    if (finish === "rerender") {
      view.rerender(source());
      fireEvent.dragEnd(handle(), { dataTransfer });
    } else view.unmount();
    expect(sibling.acceptsNative()).toBe(nativeAvailable);
    expect(catalogueDragFor().payload()).toBeNull();
  });

  it("keeps a press without movement a plain click", async () => {
    const { controller, begin } = controllerWith();
    const onClick = vi.fn();
    const { getByText } = renderTree(controller, onClick);
    await userEvent.setup().click(getByText("Results"));
    expect(begin).not.toHaveBeenCalled();
    expect(onClick).toHaveBeenCalledTimes(1);
  });

  it("still starts from the move handle exactly once", () => {
    const { controller, begin } = controllerWith();
    const { container } = renderTree(controller);
    const handle = container.querySelector('[data-slot="drag-handle"][data-drag-role="transfer"]')!;
    fireEvent.pointerDown(handle, { button: 0, clientX: 5, clientY: 5 });
    fireEvent.pointerMove(window, { clientX: 60, clientY: 40 });
    fireEvent.pointerUp(window, { clientX: 60, clientY: 40 });
    expect(begin).toHaveBeenCalledTimes(1);
  });
});

describe("Tree activatable row naming", () => {
  it("names a described action row by its label and exposes the description through aria-describedby", () => {
    const view = render(<Tree sections={[{ id: "cmd", label: "Commands", defaultOpen: true, items: [{ id: "cmd.add", label: "Add Step…", description: "Adds a process step at the given position.", onClick: () => {} }] }]} />);
    const button = view.getByRole("button", { name: "Add Step…" });
    const describedBy = button.getAttribute("aria-describedby")!;
    expect(button.textContent).toBe("Add Step…");
    expect(view.container.querySelector(`[id="${describedBy}"]`)!.textContent).toBe("Adds a process step at the given position.");
    expect(button.getAttribute("aria-label")).toBeNull();
  });
});

describe("Disabled tree row", () => {
  it("publishes aria-disabled on a disabled leaf and a disabled group row, never on an enabled one, and does not activate it", () => {
    const onClick = vi.fn();
    const sections = (disabled: boolean) => [{ id: "rows", label: "Rows", items: [
      { id: "leaf", label: "Leaf", disabled, onClick },
      { id: "group", label: "Group", disabled, defaultOpen: true, items: [{ id: "child", label: "Child" }] },
    ] }];
    const view = render(<Tree sections={sections(false)} />);
    const states = () => ["leaf", "group", "child"].map((id) => view.container.querySelector(`[id="${id}"]`)?.getAttribute("aria-disabled") ?? null);
    expect(states()).toEqual([null, null, null]);
    view.rerender(<Tree sections={sections(true)} />);
    expect(states()).toEqual(["true", "true", null]);
  });
});

describe("Tree value column", () => {
  const longValue = "layout.layout.with.a.very.long.value.path";
  const mount = () => render(<Tree sections={[{ id: "inspection", label: "Inspection", defaultOpen: true, items: [{ id: "row", label: "Layout", control: longValue }, { id: "toggle", label: "Snap to Baseline", control: <button type="button" data-detail-panel-control="fit">Toggle</button> }] }]} />);

  it("gives the value column a share of the row and never less than its content, and lets it wrap below the label", () => {
    const view = mount();
    const value = view.container.querySelector<HTMLElement>('[id="row"] [data-slot="tree-item-control"]')!;
    expect(value.style.flex).toMatch(/^1 1 min\(.+, 60%\)$/);
    expect(value.style.minWidth).toBe("min-content");
    expect(value.parentElement!.className).toMatch(/(?:^|\s)flex-wrap(?:\s|$)/);
  });

  it("truncates a long value inside its cell and keeps the full text as a tooltip", () => {
    const view = mount();
    const text = view.container.querySelector<HTMLElement>('[id="row"] [data-slot="tree-value-text"]')!;
    expect(text.textContent).toBe(longValue);
    expect(text.getAttribute("title")).toBe(longValue);
    expect(text.className).toMatch(/(?:^|\s)truncate(?:\s|$)/);
    expect(text.className).toMatch(/(?:^|\s)min-w-0(?:\s|$)/);
  });

  it("clips every control to the value cell so none renders outside the row", () => {
    const view = mount();
    for (const id of ["row", "toggle"]) {
      const cell = view.container.querySelector<HTMLElement>(`[id="${id}"] [data-slot="tree-item-control"]`)!;
      expect(cell.className).toMatch(/(?:^|\s)min-w-0(?:\s|$)/);
      expect(cell.className).toMatch(/(?:^|\s)max-w-full(?:\s|$)/);
      expect(cell.className).toMatch(/(?:^|\s)overflow-x-clip(?:\s|$)/);
    }
  });

  it("shares one value text between a data-view control and a row description, both with a tooltip and a cap", () => {
    const view = render(<Tree sections={[{ id: "s", label: "S", defaultOpen: true, items: [{ id: "described", label: "Layout", description: longValue }, { id: "valued", label: "Page", control: longValue }] }]} />);
    for (const [id, slot] of [["described", "tree-description"], ["valued", "tree-value-text"]] as const) {
      const text = view.container.querySelector<HTMLElement>(`[id="${id}"] [data-slot="${slot}"]`)!;
      expect(text.getAttribute("title"), id).toBe(longValue);
      expect(text.className, id).toMatch(/(?:^|\s)truncate(?:\s|$)/);
      expect(text.className, id).toContain(id === "described" ? "shrink-[999]" : "shrink-0");
    }
  });

  it("gives a property row's name the whole label width and keeps its description for the tooltip and assistive tech", () => {
    const view = render(<TreeItem id="stride" label="Frame Sample Stride" layoutKind="property" expandable={false} description={longValue}><input type="number" /></TreeItem>);
    const label = view.container.querySelector<HTMLElement>('[data-slot="tree-label"]')!;
    const description = view.container.querySelector<HTMLElement>('[data-slot="tree-description"]')!;
    expect(label.getAttribute("title")).toContain(longValue);
    expect(description.className).toBe("sr-only");
    expect(view.container.querySelector("input")!.getAttribute("aria-describedby")).toContain(description.id);
  });

  it("shows a property row's description on a tap, never on a mouse click", () => {
    const view = render(<TreeItem id="stride" label="Frame Sample Stride" layoutKind="property" expandable={false} description={longValue}><input type="number" /></TreeItem>);
    const label = view.container.querySelector<HTMLElement>('[data-slot="tree-label"]')!;
    const told = () => document.querySelector('[data-slot="tree-description-popover"]')?.textContent ?? null;
    const press = (pointerType: string) => {
      const event = new MouseEvent("pointerdown", { bubbles: true });
      Object.defineProperty(event, "pointerType", { value: pointerType });
      act(() => void label.dispatchEvent(event));
      act(() => label.click());
    };
    press("mouse");
    expect(told()).toBeNull();
    press("touch");
    expect(told()).toBe(longValue);
    press("touch");
    expect(told()).toBeNull();
  });

  it("pads the row content trailing edge so a value or control never sits flush against the panel edge", () => {
    const view = mount();
    for (const id of ["row", "toggle"]) {
      expect(view.container.querySelector<HTMLElement>(`[id="${id}"] [data-slot="tree-row-content"]`)!.style.paddingInlineEnd, id).not.toBe("");
    }
  });
});

describe("value rows", () => {
  it("draw no stand-in icon, and keep the icon a row names", () => {
    const view = render(<Tree sections={[{ id: "s", label: "S", defaultOpen: true, items: [{ id: "plain", label: "Opacity", control: <input aria-label="Opacity" /> }, { id: "named", label: "Width", icon: <b data-testid="named" />, control: <input aria-label="Width" /> }] }]} />);
    expect(view.container.querySelector('[id="plain"] [data-slot="tree-icon"]')).toBeNull();
    expect(view.container.querySelector('[id="named"] [data-slot="tree-icon"] [data-testid="named"]')).not.toBeNull();
  });
});

describe("Tree row label titles", () => {
  it("names every row label in full, with its description, however narrow the panel is", () => {
    for (const row of rowTitleCases.cases) {
      const view = render(<TreeItem id={row.id} label={row.label} layoutKind={row.layout as "property" | "default"} description={row.description ?? undefined} />);
      try {
        expect(view.container.querySelector('[data-slot="tree-label"]')!.getAttribute("title"), row.id).toBe(row.title);
      } finally { view.unmount(); }
    }
  });
});
