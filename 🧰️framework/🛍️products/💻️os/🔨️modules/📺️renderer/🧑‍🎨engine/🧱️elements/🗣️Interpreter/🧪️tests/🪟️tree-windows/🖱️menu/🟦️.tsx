/** 🖱️ Exercises real interpreted tree-row menu requests and their owner-bound response. */
import { PanelMenuOwnerContext } from "../../../🧷️interpreter-context/🟦️.ts";
import { UiNodeView } from "../../../🧱️node-tree/🟦️.tsx";
import type { TreeWindowsTestKit } from "../🧰️tree-windows-test-kit/🟦️.tsx";
import cases from "./cases.json";

export async function registerTreeMenuTests(kit: TreeWindowsTestKit) {
  const { expect, it, createElement, node, treeItem, UiDocumentStore, fireEvent } = kit;
  const { render, waitFor, cleanup, screen } = await import("@semio-tech/ui-react/test");
  kit.afterEach(cleanup);
  const create = (requestContextMenu: any, onIntent: any, active: () => boolean, extra: any = {}) => {
    const store = new UiDocumentStore(cases.surface);
    store.loadSnapshot({ surface: cases.surface, revision: 1, root: 1, nodes: [
      node(1, "artifact", { type: "tree", interactionDomain: null }, [2]),
      node(2, "pages", { type: "treeSection", label: "Pages", defaultOpen: true, headerToolbar: null, window: null }, [3]),
      treeItem(3, cases.row, "Page 2", extra),
    ] });
    const owner = { id: "test-owner", active: true, subscribeRetirement: () => () => {} };
    const view = render(createElement(PanelMenuOwnerContext.Provider, { value: () => ({ controllerId: "layout", active }) }, createElement(UiNodeView, { store, id: 1, context: { store, localDocumentOwner: owner, requestContextMenu, onAction: () => {}, onIntent } })));
    return { ...view, store };
  };
  it("requests the semantic row and dispatches its menu action through the panel route", async () => {
    const requests: any[] = [];
    const intents: any[] = [];
    const view = create(async (request: any) => { requests.push(request); return [{ id: "active", label: "Active page", action: cases.action, args: cases.args }]; }, (intent: any) => intents.push(intent), () => true, { target: { scope: "layout", version: 1, args: null, activation: "activateRow" } });
    fireEvent.contextMenu(view.getByRole("treeitem", { name: /Page 2/ }), { clientX: cases.point.x, clientY: cases.point.y });
    await waitFor(() => { expect(screen.getByText("Active page")).toBeTruthy(); });
    const item = screen.getByText("Active page");
    expect(requests[0]).toMatchObject({ surface: { surfaceId: cases.surface, kind: "tree", hits: [{ domain: "row", id: cases.row }] }, point: cases.point });
    expect(requests[0].windowInstanceId).toBeUndefined();
    expect(intents).toHaveLength(0);
    fireEvent.click(item);
    expect(intents).toHaveLength(1);
    expect(intents[0]).toMatchObject({ nodeKey: cases.row, action: { scope: "layout", name: cases.action, version: 1 }, args: cases.args });
  });
  it("does not present a response after its owner retires", async () => {
    let release!: (value: any[]) => void;
    let active = true;
    const view = create(() => new Promise(resolve => { release = resolve; }), () => {}, () => active);
    fireEvent.contextMenu(view.getByRole("treeitem", { name: /Page 2/ }));
    active = false;
    release([{ id: "active", label: "Active page", action: cases.action }]);
    await Promise.resolve();
    expect(screen.queryByText("Active page")).toBeNull();
    cleanup();
  });
  it("keeps an authored static menu in control of the row", async () => {
    const requests: any[] = [];
    const view = create((request: any) => { requests.push(request); return Promise.resolve([]); }, () => {}, () => true, { target: { scope: "layout", version: 1, args: null }, rowActions: [{ verb: "staticAction", icon: "folder", label: "Static action", placement: "menu" }] });
    fireEvent.contextMenu(view.getByRole("treeitem", { name: /Page 2/ }));
    await waitFor(() => { expect(screen.getByText("Static action")).toBeTruthy(); });
    expect(requests).toHaveLength(0);
  });
}
