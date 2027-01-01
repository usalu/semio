type TestSource = { readonly url: string };

/** 🧭️ Grid cell picks (ticket 26/11/20 COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR): the language-neutral fixture
 * `🖱️ui/🧪️tests/🧫️fixtures/📊️table-picks` drives a table bound to a selection domain through pointer and keyboard
 * gestures and compares the `interactionSelect` intents it emits; Testing Library's role queries are the third-party oracle
 * for the grid's accessibility tree (`aria-selected` on every pickable cell, `aria-multiselectable` on the grid). */
export async function registerTests1(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: any, source: TestSource): Promise<void> {
  const { UiDocumentStore, UiNodeView, tableWindowStepCellV1, tablePickRectangleV1 } = dependencies;
  const { describe, expect, it, afterEach } = vitest;

  const { act, cleanup, fireEvent, render, screen } = await import("@semio-tech/ui-react/test");
  const { createElement } = await import("react");
  const { readFileSync } = await import("node:fs");
  const { dirname, join } = await import("node:path");
  const { fileURLToPath } = await import("node:url");
  const { UiPresenceOverlayContext } = await import("../../👥️presence-overlay/🟦️.ts");
  const { InteractionSelectionContextV1, registerLeftoverSelectionPortV1 } = await import("../../🗺️element-host-registry/🟦️.ts");
  const { GuestDocumentWindowContext } = await import("../../🧭️local-document-owner/🟦️.ts");

  const fixture = JSON.parse(readFileSync(join(dirname(fileURLToPath(source.url)), "../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/📊️table-picks/🔣️.json"), "utf8"));

  const addresses = JSON.parse(readFileSync(join(dirname(fileURLToPath(source.url)), "../../../../../../../🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/🧪️tests/🧫️fixtures/table-cell-pick.json"), "utf8"));

  const layout = { kind: "stack", axis: "vertical", gap: "none", padding: { all: "none" }, align: "stretch", justify: "start", grow: false, wrap: false };
  const record = (id: number, key: string, component: any, children: number[] = [], bindings: any[] = []) => ({ id, key, component, layout, style: {}, activity: "idle", disabled: false, transition: null, accessibility: {}, bindings, menu: null, children });

  function documentSnapshot(tableKey = "grid") {
    const surface = "panel:table-picks";
    const select = { trigger: "activate", action: { scope: fixture.controller, name: fixture.verb, version: 1 }, args: { domainId: fixture.domain }, capability: null };
    const table = record(0, tableKey, { type: "table", label: "Sheet1", columns: fixture.columns, interactionDomain: fixture.domain, granularity: fixture.granularity, window: { total: fixture.rows.length, offset: 0, rowExtent: "standard" } }, fixture.rows.map((_: unknown, index: number) => index + 1), [select]);
    const rows = fixture.rows.map((row: any, index: number) => record(index + 1, row.key, { type: "tableRow", cells: row.cells, rowActions: [], target: null, cellIds: row.cellIds }));
    return { surface, revision: 1, root: 0, nodes: [table, ...rows] };
  }

  function mount(onIntent: (intent: any) => void, selected: readonly string[] = []) {
    const snapshot = documentSnapshot();
    const store = new UiDocumentStore(snapshot.surface);
    store.loadSnapshot(snapshot);
    const view = createElement(UiNodeView, { store, id: snapshot.root, context: { store, onAction: () => {}, onIntent } });
    const byKey = new Map(selected.map((id) => [id, { selected: true }]));
    return render(createElement(UiPresenceOverlayContext.Provider, { value: { byKey } }, view));
  }

  const cellOf = (id: string) => document.querySelector<HTMLElement>(`[data-table-cell-id="${id}"]`)!;
  const picked = (intent: any) => ({ merge: intent.input.merge, ids: JSON.parse(intent.input.targets).map((target: any) => target.id) });

  afterEach(() => cleanup());

  describe("grid cell picks", () => {
    it("reads fallback selection only from the app that owns the mounted grid", () => {
      const root = {}, hosted = "hosted-editor";
      const [primaryCell, hostedCell] = fixture.rows[0].cellIds;
      const overlays = new Map([[null, { ids: [primaryCell] }], [hosted, { ids: [hostedCell] }]]);
      const retire = registerLeftoverSelectionPortV1({
        subscribe: () => () => {},
        overlay: (scope, program) => scope === root ? overlays.get(program ?? null) ?? null : null,
        itemSelected: (id, ids) => ids?.includes(id) ?? false,
      });
      const grid = (program: string | null) => {
        const snapshot = documentSnapshot();
        const store = new UiDocumentStore(snapshot.surface);
        store.loadSnapshot(snapshot);
        const port = { root, program, subscribe: () => () => {}, selection: () => null };
        return createElement(InteractionSelectionContextV1.Provider, { value: port },
          createElement(UiNodeView, { store, id: snapshot.root, context: { store, onAction: () => {}, onIntent: () => {} } }));
      };
      try {
        const view = render(createElement("div", null, grid(null), grid(hosted)));
        const grids = screen.getAllByRole("grid");
        expect(grids.map(node => [...node.querySelectorAll('[role="gridcell"][aria-selected="true"]')].map(cell => cell.getAttribute("data-table-cell-id")))).toEqual([[primaryCell], [hostedCell]]);
        view.unmount();
      } finally { retire(); }
    });
    it("exposes the grid as a multiselectable ARIA grid whose cells carry their selected state", () => {
      mount(() => {}, fixture.selected);
      const grid = screen.getByRole("grid", { name: "Sheet1" });
      expect(grid.getAttribute("aria-multiselectable")).toBe("true");
      const cells = Array.from(grid.querySelectorAll<HTMLElement>("[role='gridcell']"));
      expect(cells.map((cell) => cell.getAttribute("data-table-cell-id"))).toEqual(fixture.rows.flatMap((row: any) => row.cellIds));
      for (const cell of cells) expect(cell.getAttribute("aria-selected")).toBe(String(fixture.selected.includes(cell.getAttribute("data-table-cell-id"))));
      expect(Array.from(grid.querySelectorAll<HTMLElement>("[data-selected]")).map((cell) => cell.getAttribute("data-table-cell-id"))).toEqual(fixture.selected);
      expect(cells.every((cell) => cell.tabIndex === -1)).toBe(true);
    });

    it("names the sheet tree after its section header for assistive technology, and a detached section too", () => {
      const nodes = (sectionRoot: boolean) => sectionRoot
        ? [record(0, "xlsx-sheets", { type: "treeSection", label: "Sheets", defaultOpen: true }, [1]), record(1, "xlsx-sheet-0", { type: "treeItem", label: "Calc", rowActions: [] })]
        : [record(0, "tree", { type: "tree" }, [1]), record(1, "xlsx-sheets", { type: "treeSection", label: "Sheets", defaultOpen: true }, [2]), record(2, "xlsx-sheet-0", { type: "treeItem", label: "Calc", rowActions: [] })];
      for (const sectionRoot of [false, true]) {
        const store = new UiDocumentStore("panel:sheets");
        store.loadSnapshot({ surface: "panel:sheets", revision: 1, root: 0, nodes: nodes(sectionRoot) });
        const view = render(createElement(UiNodeView, { store, id: 0, context: { store, onAction: () => {}, onIntent: () => {} } }));
        expect(screen.getByRole("tree", { name: "Sheets" })).toBeTruthy();
        view.unmount();
      }
    });

    it("reveals a selected unloaded cell without stealing focus or issuing another selection", () => {
      const total = { rows: 5000, columns: 40 };
      const address = addresses.cases.find((entry: any) => entry.row >= fixture.rows.length && entry.column >= fixture.columns.length && entry.row < total.rows && entry.column < total.columns);
      expect(address).toBeDefined();
      const snapshot = documentSnapshot(address.table);
      const store = new UiDocumentStore(snapshot.surface);
      store.loadSnapshot(snapshot);
      const intents: any[] = [];
      const node = createElement(UiNodeView, { store, id: 0, context: { store, onAction: () => {}, onIntent: (intent: any) => intents.push(intent) } });
      let notify: () => void = () => {};
      let selection = [address.id];
      const port = {
        subscribe: (listener: () => void) => { notify = listener; return () => {}; },
        selection: (domain: string) => domain === fixture.domain ? selection : null,
      };
      const view = render(createElement(GuestDocumentWindowContext.Provider, { value: address.window },
        createElement(InteractionSelectionContextV1.Provider, { value: port }, node)));
      const scroller = view.container.querySelector<HTMLElement>('[data-slot="table-window-scroll"]')!;
      Object.defineProperty(scroller, "clientHeight", { configurable: true, value: 200 });
      Object.defineProperty(scroller, "clientWidth", { configurable: true, value: 400 });
      const focus = document.activeElement;
      expect(scroller.scrollTop).toBe(0);
      expect(scroller.scrollLeft).toBe(0);
      const expanded = documentSnapshot(address.table);
      (expanded.nodes[0] as any).component.window.total = total.rows;
      (expanded.nodes[0] as any).component.columnWindow = { total: total.columns, offset: 0, rowExtent: "standard" };
      act(() => store.loadSnapshot({ ...expanded, revision: snapshot.revision + 1 }));
      expect(scroller.scrollTop).toBeGreaterThan(0);
      expect(scroller.scrollLeft).toBeGreaterThan(0);
      const originalTop = scroller.scrollTop;
      const originalLeft = scroller.scrollLeft;
      scroller.scrollTop = 0;
      scroller.scrollLeft = 0;
      selection = [...selection];
      act(notify);
      expect(scroller.scrollTop).toBe(0);
      expect(scroller.scrollLeft).toBe(0);
      const nextRow = 902;
      const header = scroller.querySelector<HTMLElement>('[aria-rowindex="1"]')!;
      const pitch = Number.parseFloat(header.style.height);
      selection = [address.id.replace(/^table-cell:[0-9]+:/u, `table-cell:${nextRow}:`)];
      act(notify);
      expect(scroller.scrollTop).toBe(originalTop + (nextRow - address.row) * pitch);
      expect(scroller.scrollLeft).toBe(originalLeft);
      selection = [address.id];
      act(notify);
      expect(scroller.scrollTop).toBe(address.row * pitch);
      expect(scroller.scrollLeft).toBe(originalLeft);
      expect(document.activeElement).toBe(focus);
      expect(intents).toEqual([]);
    });

    it("keeps retained selection scoped to the current document window", () => {
      const address = addresses.cases[0];
      const snapshot = documentSnapshot(address.table);
      snapshot.nodes[1]!.component.cellIds = [address.scope, ...fixture.rows[0].cellIds.slice(1)];
      const store = new UiDocumentStore(snapshot.surface);
      store.loadSnapshot(snapshot);
      const node = createElement(UiNodeView, { store, id: 0, context: { store, onAction: () => {}, onIntent: () => {} } });
      const ids = [address.id];
      const port = { subscribe: () => () => {}, selection: () => ids };
      const mountWindow = (windowId: string) => createElement(GuestDocumentWindowContext.Provider, { value: windowId },
        createElement(InteractionSelectionContextV1.Provider, { value: port }, node));
      const view = render(mountWindow(address.window));
      expect(cellOf(address.scope).getAttribute("aria-selected")).toBe("true");
      view.rerender(mountWindow("other"));
      expect(cellOf(address.scope).getAttribute("aria-selected")).toBe("false");
      view.rerender(mountWindow(address.window));
      expect(cellOf(address.scope).getAttribute("aria-selected")).toBe("true");
    });

    it("keeps frozen cell coordinates and picks aligned with a distant streamed window", () => {
      const snapshot = documentSnapshot();
      const table = snapshot.nodes[0] as any;
      table.component.columns = ["A", "AE", "AF"];
      table.component.window = { total: 100, offset: 20, rowExtent: "standard" };
      table.component.columnWindow = { total: 100, offset: 30, rowExtent: "standard" };
      table.component.frozenRows = 1;
      table.component.frozenColumns = 1;
      table.children = [1, 2, 3];
      snapshot.nodes = [table, ...[0, 20, 21].map((row, i) => record(i + 1, `row-${row}`, { type: "tableRow", cells: ["fixed", "middle", "end"], cellIds: [0, 30, 31].map((column) => `r${row}c${column}`), rowActions: [], target: null }))];
      const store = new UiDocumentStore(snapshot.surface);
      store.loadSnapshot(snapshot);
      const intents: any[] = [];
      const view = render(createElement(UiNodeView, { store, id: 0, context: { store, onAction: () => {}, onIntent: (intent: any) => intents.push(intent) } }));
      const rows = Array.from(view.container.querySelectorAll<HTMLElement>("[data-table-row-index]"));
      expect(rows.map((row) => row.getAttribute("data-table-row-index"))).toEqual(["0", "20", "21"]);
      expect(Array.from(rows[1]!.querySelectorAll<HTMLElement>("[data-table-column-index]")).map((cell) => cell.getAttribute("data-table-column-index"))).toEqual(["0", "30", "31"]);
      expect(rows[0]!.style.position).toBe("sticky");
      expect(rows[1]!.querySelector<HTMLElement>('[data-table-column-index="0"]')!.style.position).toBe("sticky");
      fireEvent.mouseDown(rows[1]!.querySelector<HTMLElement>('[data-table-column-index="30"]')!, { button: 0 });
      expect(picked(intents[0])).toEqual({ merge: "replace", ids: ["r20c30"] });
    });

    it("leaves a table without a domain unselectable", () => {
      const snapshot = documentSnapshot();
      (snapshot.nodes[0] as any).component.interactionDomain = null;
      (snapshot.nodes[0] as any).bindings = [];
      const store = new UiDocumentStore(snapshot.surface);
      store.loadSnapshot(snapshot);
      const intents: any[] = [];
      render(createElement(UiNodeView, { store, id: 0, context: { store, onAction: () => {}, onIntent: (intent: any) => intents.push(intent) } }));
      const grid = screen.getByRole("grid", { name: "Sheet1" });
      expect(grid.getAttribute("aria-multiselectable")).toBeNull();
      expect(grid.querySelector("[aria-selected]")).toBeNull();
      fireEvent.mouseDown(screen.getByText("5"));
      expect(intents).toEqual([]);
    });

    for (const scenario of fixture.scenarios) {
      it(`emits the fixture's intents: ${scenario.name}`, () => {
        const intents: any[] = [];
        mount((intent) => intents.push(intent));
        for (const step of scenario.steps) {
          const modifiers = { ctrlKey: step.ctrl === true, shiftKey: step.shift === true };
          if (step.gesture === "mouseDown") fireEvent.mouseDown(cellOf(step.cell), { button: 0, ...modifiers });
          else if (step.gesture === "mouseEnter") fireEvent.mouseEnter(cellOf(step.cell), { buttons: 1 });
          else if (step.gesture === "mouseUp") fireEvent.mouseUp(document);
          else {
            fireEvent.keyDown(cellOf(step.cell), { key: step.key, metaKey: step.meta === true, ...modifiers });
            if (step.focus) expect(document.activeElement).toBe(cellOf(step.focus));
          }
        }
        expect(intents.map(picked)).toEqual(scenario.intents);
        for (const intent of intents) {
          expect(intent.trigger).toBe("activate");
          expect(intent.action.name).toBe(fixture.verb);
          expect(intent.args).toEqual({ domainId: fixture.domain });
          expect(intent.input.method).toBe("pick");
          expect(JSON.parse(intent.input.targets).every((target: any) => target.granularity === fixture.granularity)).toBe(true);
        }
      });
    }

    it("waits for the first virtual row before focusing and selecting the grid origin", () => {
      const first = documentSnapshot();
      const last = documentSnapshot();
      (first.nodes[0] as any).component.window.total = 1000;
      (last.nodes[0] as any).component.window = { total: 1000, offset: 100, rowExtent: "standard" };
      const store = new UiDocumentStore(first.surface);
      store.loadSnapshot(last);
      const intents: any[] = [];
      render(createElement(UiNodeView, { store, id: first.root, context: { store, onAction: () => {}, onIntent: (intent: any) => intents.push(intent) } }));
      const start = cellOf("Sheet1!B2");
      start.focus();
      expect(fireEvent.keyDown(start, { key: "Home", ctrlKey: true })).toBe(false);
      expect(intents).toEqual([]);
      act(() => store.loadSnapshot({ ...first, revision: first.revision + 1 }));
      expect(document.activeElement).toBe(cellOf("Sheet1!A1"));
      expect(intents.map(picked)).toEqual([{ merge: "replace", ids: ["Sheet1!A1"] }]);
    });

    it("leaves a modified navigation key to a dirty draft or IME", () => {
      const intents: any[] = [];
      mount((intent) => intents.push(intent));
      const origin = cellOf("Sheet1!B2");
      const field = document.createElement("input");
      origin.appendChild(field);
      field.focus();
      field.setAttribute("data-draft-dirty", "true");
      expect(fireEvent.keyDown(field, { key: "Home", ctrlKey: true })).toBe(true);
      field.removeAttribute("data-draft-dirty");
      expect(fireEvent.keyDown(field, { key: "Home", ctrlKey: true, isComposing: true })).toBe(true);
      expect(document.activeElement).toBe(field);
      expect(intents).toEqual([]);
    });

    it("keeps a pick gesture off the browser's own focus scroll and text-drag autoscroll, yet leaves a cell being edited to its caret", () => {
      mount(() => {});
      const origin = cellOf("Sheet1!B2");
      const field = document.createElement("input");
      origin.appendChild(field);
      const focusScrolls: unknown[] = [];
      const focus = field.focus.bind(field);
      field.focus = (options?: FocusOptions) => { focusScrolls.push(options?.preventScroll); focus(options); };
      expect(fireEvent.mouseDown(origin, { button: 0 })).toBe(false);
      expect(focusScrolls).toEqual([true]);
      expect(document.activeElement).toBe(field);
      expect(fireEvent.mouseDown(origin, { button: 0 })).toBe(true);
      expect(fireEvent.mouseDown(cellOf("Sheet1!A1"), { button: 0 })).toBe(false);
      expect(document.activeElement).toBe(cellOf("Sheet1!A1"));
    });

    it("moves focus with the arrow keys and keeps the selected cell focusable", () => {
      mount(() => {});
      cellOf("Sheet1!B2").focus();
      fireEvent.keyDown(cellOf("Sheet1!B2"), { key: "ArrowDown" });
      expect(document.activeElement).toBe(cellOf("Sheet1!B3"));
    });

    it("steps a cell by the fixture's arrow law and spans rectangles in row-major order", () => {
      for (const law of fixture.stepLaw) expect(tableWindowStepCellV1(law.key, { row: law.from[0], column: law.from[1] }, law.rows, law.columns), law.key).toEqual(law.to === null ? null : { row: law.to[0], column: law.to[1] });
      const cells = fixture.rows.flatMap((row: any, rowIndex: number) => row.cellIds.map((id: string, column: number) => ({ row: rowIndex, column, id })));
      const rectangle = tablePickRectangleV1({ row: 2, column: 2, id: "Sheet1!C3" }, { row: 1, column: 1, id: "Sheet1!B2" }, cells, fixture.granularity);
      expect(rectangle.map((target: any) => target.id)).toEqual(["Sheet1!B2", "Sheet1!C2", "Sheet1!B3", "Sheet1!C3"]);
      const beyond = tablePickRectangleV1({ row: 0, column: 0, id: "Sheet1!A1" }, { row: 900, column: 0, id: "Sheet1!A901" }, cells, fixture.granularity);
      expect(beyond.map((target: any) => target.id)).toEqual(["Sheet1!A1", "Sheet1!A2", "Sheet1!A3", "Sheet1!A901"]);
    });
  });
}
