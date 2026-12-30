/** 🧬️ The authored window data and granularity row pick tests. */
import hover from "../../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/tree-hover.json";
import directHover from "../../../../../../../🔌️plugin/🧪️tests/🕹️interaction-selection-laws/👆️hover-targets.json";
import { uiIntentToActionDescriptor } from "../../../🎬️intent-descriptor/🟦️.ts";
import inspectorHover from "../../../../../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/🖱️channel-hover.json";
import accessibleLabels from "./accessible-labels.json";
import type { TreeWindowsTestKit } from "../🧰️tree-windows-test-kit/🟦️.tsx";
import { TREE_ROW_REORDER_MIME } from "../../../🌲️tree-panel-boundary/🟦️.ts";

/** 🎯 Registers the cleanup hook, the authored window and key data and the granularity pick tests. */
export function registerWindowDataAndGranularityPickTests(kit: TreeWindowsTestKit): void {
  const { SURFACE, UiDocumentStore, afterEach, cleanup, expect, fireEvent, it, mount, node, rowHeightPx, selectBinding, stubRect, treeItem, treeItemToTreeData } = kit;
  afterEach(() => cleanup());
  it("carries a container's authored window and its authored key onto the tree data, never the volatile node id", () => {
    const store = new UiDocumentStore(SURFACE);
    store.loadSnapshot({
      surface: SURFACE,
      revision: 1,
      root: 1,
      nodes: [treeItem(1, "objects", "Objects", { window: { rowExtent: "standard", total: 4096, offset: 128 } }, [2]), treeItem(2, "objects.7", "Object 7")],
    });
    const state = store.getState();
    const record = state.nodes.get(1);
    const data = treeItemToTreeData(store, state, { record, props: record.component }, { store, onAction: () => {}, onIntent: () => {} }, { byKey: new Map() });
    expect(data.window).toEqual({ rowExtent: "standard", total: 4096, offset: 128 });
    expect(data.windowKey).toBe("objects");
    expect(data.id).toBe(`${SURFACE}/objects`);
    const leaf = state.nodes.get(2);
    const leafData = treeItemToTreeData(store, state, { record: leaf, props: leaf.component }, { store, onAction: () => {}, onIntent: () => {} }, { byKey: new Map() });
    expect(leafData.window).toBeUndefined();
    expect(leafData.windowKey).toBe("objects.7");
  });
  it("puts a row's nested tree below the row and leaves plain controls in its value cell", () => {
    const store = new UiDocumentStore(SURFACE);
    store.loadSnapshot({
      surface: SURFACE,
      revision: 1,
      root: 1,
      nodes: [
        treeItem(1, "document", "Document", {}, [2]), node(2, "controls", { type: "container" }, [3]), node(3, "add", { type: "treeSection", label: "Add", defaultOpen: true }, []),
        treeItem(4, "scenes", "Scenes", {}, [5]), node(5, "buttons", { type: "container" }, [6]), node(6, "create", { type: "text", value: "Create" }),
      ],
    });
    const state = store.getState();
    const data = (id: number) => { const record = state.nodes.get(id); return treeItemToTreeData(store, state, { record, props: record.component }, { store, onAction: () => {}, onIntent: () => {} }, { byKey: new Map() }); };
    expect([Boolean(data(1).content), Boolean(data(1).control)]).toEqual([true, false]);
    expect([Boolean(data(4).content), Boolean(data(4).control)]).toEqual([false, true]);
  });
  it("uses authored accessible names for interpreted tree rows and preserves the visible-label fallback", () => {
    const labelled = (record: any, label: string) => ({ ...record, accessibility: { ...record.accessibility, label } });
    const probe = new UiDocumentStore(SURFACE);
    const probeRow = labelled(treeItem(3, "leaf", accessibleLabels.leaf.visible), accessibleLabels.leaf.accessible);
    probe.loadSnapshot({ surface: SURFACE, revision: 1, root: 3, nodes: [probeRow] });
    const record = probe.getState().nodes.get(3);
    expect(record.accessibility.label).toBe(accessibleLabels.leaf.accessible);
    expect(treeItemToTreeData(probe, probe.getState(), { record, props: record.component }, { store: probe, onAction: () => {}, onIntent: () => {} }, { byKey: new Map() }).ariaLabel).toBe(accessibleLabels.leaf.accessible);
    const rendered = mount([
      node(1, "tree", { type: "tree" }, [2]),
      node(2, "section", { type: "treeSection", label: "Checks", defaultOpen: true }, [3, 4, 6, 8]),
      labelled(treeItem(3, "leaf", accessibleLabels.leaf.visible), accessibleLabels.leaf.accessible),
      labelled(treeItem(4, "group", accessibleLabels.group.visible, { defaultOpen: true }, [5]), accessibleLabels.group.accessible),
      treeItem(5, "child", "Child"),
      labelled(treeItem(6, "property", accessibleLabels.property.visible, {}, [7]), accessibleLabels.property.accessible),
      node(7, "property.value", { type: "text", value: "20" }),
      treeItem(8, "fallback", accessibleLabels.fallback),
    ], 1, () => {});
    for (const row of [accessibleLabels.leaf, accessibleLabels.group, accessibleLabels.property]) {
      const item = rendered.getByRole("treeitem", { name: row.accessible });
      expect(item.getAttribute("aria-label")).toBe(row.accessible);
      expect(item.textContent).toContain(row.visible);
    }
    const leaf = rendered.getByRole("treeitem", { name: accessibleLabels.leaf.accessible });
    expect(leaf.id.endsWith("/leaf")).toBe(true);
    expect(accessibleLabels.leaf.accessible.length).toBeGreaterThan(accessibleLabels.leaf.visible.length);
    const fallback = rendered.getByRole("treeitem", { name: accessibleLabels.fallback });
    expect(fallback.hasAttribute("aria-label")).toBe(false);
  });
  it("places a diagram below its disclosure label and keeps inline fields in the value column", () => {
    const rendered = mount([
      node(1, "diagrams", { type: "tree" }, [2]),
      node(2, "cards", { type: "treeSection", label: "Diagrams", defaultOpen: true, window: { rowExtent: "standard", total: 2, offset: 0 } }, [3, 6]),
      treeItem(3, "matrix", "Combination matrix", {}, [4]),
      node(4, "matrix.card", { type: "container", role: "plain" }, [5]),
      node(5, "matrix.plot", { type: "surface", kind: "canvas-2d", docSchema: "canvas-2d@1", doc: { bytes: [] } }),
      treeItem(6, "inputs", "Input", {}, [7]),
      node(7, "inputs.value", { type: "text", value: "2.5" }),
    ], 1, () => {});
    const matrix = rendered.getByText("Combination matrix");
    const plot = rendered.container.querySelector('[data-ui-node-key="matrix.plot"]');
    expect(plot?.closest('[data-slot="tree-item-content"]')).toBeTruthy();
    expect(plot?.closest('[data-slot="tree-item-control"]')).toBeNull();
    expect(rendered.getByText("2.5").closest('[data-slot="tree-item-control"]')).not.toBeNull();
    fireEvent.click(matrix);
    expect(rendered.container.querySelector('[data-ui-node-key="matrix.plot"]')).toBeNull();
  });
  it("synthesises the tree-level interactionSelect pick for a granularity row that binds nothing itself", () => {
    const intents: any[] = [];
    const rendered = mount(
      [
        node(1, "outliner", { type: "tree", interactionDomain: "outliner.objects" }, [2], [selectBinding]),
        node(2, "outliner.objects", { type: "treeSection", label: "Objects", defaultOpen: true, headerToolbar: null, window: null }, [3]),
        treeItem(3, "seed-left-001", "Seed Left", { granularity: "piece" }),
      ],
      1,
      (intent) => intents.push(intent),
    );
    fireEvent.click(rendered.getByText("Seed Left"));
    expect(intents.length).toBe(1);
    expect(intents[0].nodeKey).toBe("outliner");
    expect(intents[0].action).toEqual({ scope: "outliner", name: "interactionSelect", version: 1 });
    expect(intents[0].args).toEqual({ domainId: "outliner.objects" });
    expect(intents[0].input).toEqual({ merge: "replace", method: "pick", targets: JSON.stringify([{ granularity: "piece", id: "seed-left-001" }]) });
  });
  it("resolves a shift-click range pick over every row between the anchor and the clicked row", () => {
    const intents: any[] = [];
    const rendered = mount(
      [
        node(1, "outliner", { type: "tree", interactionDomain: "outliner.objects" }, [2], [selectBinding]),
        node(2, "outliner.objects", { type: "treeSection", label: "Objects", defaultOpen: true, headerToolbar: null, window: null }, [3, 4, 5]),
        treeItem(3, "seed-first-001", "Seed First", { granularity: "piece" }),
        treeItem(4, "seed-middle-002", "Seed Middle", { granularity: "piece" }),
        treeItem(5, "seed-last-003", "Seed Last", { granularity: "piece" }),
      ],
      1,
      (intent) => intents.push(intent),
    );
    fireEvent.click(rendered.getByText("Seed First"));
    fireEvent.click(rendered.getByText("Seed Last"), { shiftKey: true });
    expect(intents.length).toBe(2);
    const ranged = JSON.parse(intents[1].input.targets).map((target: { id: string }) => target.id).sort();
    expect(ranged).toEqual(["seed-first-001", "seed-last-003", "seed-middle-002"]);
    expect(intents[1].input.merge).toBe("replace");
  });
  it("dispatches the mounted tree drop with document and step IDs at the released edge", () => {
    const intents: unknown[] = [];
    const mime = TREE_ROW_REORDER_MIME;
    const action = { scope: "process3d", name: "dropStep", version: 1 };
    const binding = { trigger: "drop", action, args: null, capability: null };
    const dragRow = (id: number, key: string, label: string) => treeItem(id, key, label, {
      draggable: true,
      dragData: { [mime]: JSON.stringify({ documentId: "active-document", stepId: key }) },
    }, [], [binding]);
    const rendered = mount([
      node(1, "timeline", { type: "tree" }, [2], [binding]),
      node(2, "steps", { type: "treeSection", label: "Steps", defaultOpen: true }, [3, 4]),
      dragRow(3, "cut-1", "First cut"),
      dragRow(4, "cut-2", "Second cut"),
    ], 1, intent => intents.push(intent));
    const source = rendered.getByText("First cut").closest<HTMLElement>('[role="treeitem"]')!;
    const handle = source.querySelector<HTMLElement>('[data-slot="drag-handle"]')!;
    const target = rendered.getByText("Second cut").closest<HTMLElement>('[role="treeitem"]')!;
    stubRect(target, 1, 1);
    const values = new Map<string, string>();
    const dataTransfer = {
      get types() { return [...values.keys()]; },
      getData: (kind: string) => values.get(kind) ?? "",
      setData: (kind: string, value: string) => values.set(kind, value),
      effectAllowed: "none",
      dropEffect: "none",
    };
    fireEvent.pointerDown(handle);
    expect(source.getAttribute("draggable")).toBe("true");
    fireEvent.dragStart(source, { dataTransfer });
    expect(dataTransfer.effectAllowed).toBe("move");
    const event = new MouseEvent("drop", { bubbles: true, cancelable: true, clientY: 1.9 * rowHeightPx });
    Object.defineProperty(event, "dataTransfer", { value: dataTransfer });
    target.dispatchEvent(event);
    expect(intents).toMatchObject([{ nodeKey: "timeline", action, input: {
      documentId: "active-document", stepId: "cut-1", targetId: "cut-2", dropPosition: "after",
    } }]);
    expect(uiIntentToActionDescriptor(intents[0] as never).args).toEqual({ documentId: "active-document", stepId: "cut-1", targetId: "cut-2", dropPosition: "after" });
  });
  it("keeps ordinary tree MIME drops on their authored action arguments", () => {
    const intents: unknown[] = [];
    const mime = "application/x-semio-norm-row";
    const action = { scope: "outliner", name: "moveEntity", version: 1 };
    const args = { path: "rows", over: "row-b" };
    const rendered = mount([
      node(1, "outliner", { type: "tree" }, [2], [{ trigger: "drop", action, args, capability: null }]),
      node(2, "rows", { type: "treeSection", label: "Rows", defaultOpen: true }, [3]),
      treeItem(3, "row-b", "Row B", { draggable: true, dragData: { [mime]: '{"id":"row-b"}' } }),
    ], 1, async intent => { intents.push(intent); });
    const row = rendered.getByText("Row B").closest<HTMLElement>('[role="treeitem"]')!;
    fireEvent.drop(row, { dataTransfer: { types: [mime], getData: (kind: string) => kind === mime ? '{"id":"row-a"}' : "" } });
    expect(intents).toMatchObject([{ nodeKey: "outliner", action, args, input: null }]);
  });
  it("clears the pointer channel when the pointer leaves a hovered graph row", () => {
    const intents: any[] = [];
    const binding = {
      trigger: "hoverPreview", action: {scope: "outliner", name: "interactionHover", version: 1},
      args: {domainId: hover.domain, channel: hover.channel, targets: JSON.stringify(hover.enter)}, capability: null,
    };
    const rendered = mount([
      node(1, "outliner", {type: "tree", interactionDomain: hover.domain}, [2]),
      node(2, "section", {type: "treeSection", label: "Outputs", defaultOpen: true, headerToolbar: null, window: null}, [3]),
      treeItem(3, hover.row, "Shape", {granularity: "handle"}, [], [binding]),
    ], 1, (intent) => intents.push(intent));
    const row = rendered.getByText("Shape");
    row.dispatchEvent(new MouseEvent("mouseover", {bubbles: true}));
    row.dispatchEvent(new MouseEvent("mouseout", {bubbles: true, relatedTarget: document.body}));
    expect(intents.map(intent => intent.input?.targets ?? intent.args.targets)).toEqual([JSON.stringify(hover.enter), JSON.stringify(hover.leave)]);
    expect(intents.map(intent => intent.args.channel)).toEqual([hover.channel, hover.channel]);
  });
  it("publishes and clears the object hover binding on an accessible PDF text button", () => {
    const intents: unknown[] = [];
    const target = "p0:t1";
    const args = { domainId: "objects", channel: "pointer", targets: JSON.stringify([{ granularity: "object", id: target }]) };
    const binding = { trigger: "hoverPreview", action: { scope: "pdf", name: "interactionHover", version: 1 }, args, capability: null };
    const rendered = mount([node(1, target, { type: "button", label: "Second font Times", icon: "" }, [], [binding])], 1, intent => { intents.push(intent); });
    const row = rendered.getByRole("button", { name: "Second font Times" });
    fireEvent.pointerEnter(row, { pointerType: "mouse" });
    fireEvent.pointerLeave(row, { pointerType: "mouse", relatedTarget: document.body });
    expect(intents).toMatchObject([
      { nodeKey: target, action: binding.action, args },
      { nodeKey: target, action: binding.action, args, input: { targets: "[]" } },
    ]);
  });
  it("keeps a long direct graph target and applies the merged pointer clear", () => {
    const source = directHover.cases[0];
    const args = {
      domainId: directHover.domain, channel: directHover.channel,
      targetId: source.args.targetId, granularityId: source.args.granularityId,
    };
    const intents: any[] = [];
    const binding = { trigger: "hoverPreview", action: {scope: "outliner", name: "interactionHover", version: 1}, args, capability: null };
    const rendered = mount([
      node(1, "outliner", {type: "tree", interactionDomain: directHover.domain}, [2]),
      node(2, "section", {type: "treeSection", label: "Outputs", defaultOpen: true, headerToolbar: null, window: null}, [3]),
      treeItem(3, args.targetId!, "Long channel", {granularity: "handle"}, [], [binding]),
    ], 1, (intent) => intents.push(intent));
    const row = rendered.getByText("Long channel");
    row.dispatchEvent(new MouseEvent("mouseover", {bubbles: true}));
    row.dispatchEvent(new MouseEvent("mouseout", {bubbles: true, relatedTarget: document.body}));
    const descriptors = intents.map(uiIntentToActionDescriptor);
    expect(descriptors.map(descriptor => descriptor.action)).toEqual(["interactionHover", "interactionHover"]);
    expect(descriptors[0].args).toEqual(args);
    expect(descriptors[1].args).toEqual({...args, targets: "[]"});
  });
  it("publishes one hover for a spatial input across its label and axis controls", () => {
    const source = inspectorHover.cases.find(row => row.kind === "literal")!;
    const args = {
      domainId: inspectorHover.domainId, channel: inspectorHover.channel,
      targetId: source.target.id, granularityId: source.target.granularity,
    };
    const intents: any[] = [];
    const binding = { trigger: "hoverPreview", action: { scope: "outliner", name: "interactionHover", version: 1 }, args, capability: null };
    const rendered = mount([
      node(1, source.key + ".coordinates", { type: "container", role: "group", label: source.label }, [2], [binding]),
      node(2, "axis", { type: "input", kind: "number", value: "1" }),
    ], 1, intent => intents.push(intent));
    const label = rendered.getByRole("heading", { name: source.label });
    const axis = rendered.container.querySelector("input")!;
    expect(axis).toBeTruthy();
    label.dispatchEvent(new MouseEvent("pointerover", { bubbles: true }));
    label.dispatchEvent(new MouseEvent("pointerout", { bubbles: true, relatedTarget: axis }));
    axis.dispatchEvent(new MouseEvent("pointerover", { bubbles: true, relatedTarget: label }));
    expect(intents.map(uiIntentToActionDescriptor).map(descriptor => descriptor.args)).toEqual([args]);
    axis.dispatchEvent(new MouseEvent("pointerout", { bubbles: true, relatedTarget: document.body }));
    expect(intents.map(uiIntentToActionDescriptor).map(descriptor => descriptor.args)).toEqual([args, {...args, targets: "[]"}]);
  });
  it("leaves a row that activates its own target verb on that verb, granularity or not", () => {
    const intents: any[] = [];
    const own = { scope: "outliner", version: 1, args: { objectKind: "Seed Left" }, activation: "addObjectKind" };
    const rendered = mount(
      [
        node(1, "outliner", { type: "tree", interactionDomain: "outliner.objects" }, [2], [selectBinding]),
        node(2, "outliner.objects", { type: "treeSection", label: "Objects", defaultOpen: true, headerToolbar: null, window: null }, [3]),
        treeItem(3, "seed-left-001", "Seed Left", { granularity: "piece", target: own }),
      ],
      1,
      (intent) => intents.push(intent),
    );
    fireEvent.click(rendered.getByText("Seed Left"));
    expect(intents.length).toBe(1);
    expect(intents[0].action.name).toBe("addObjectKind");
    expect(intents[0].input).toBeNull();
  });
}
