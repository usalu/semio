type TestSource = { readonly url: string };

/** 🧭️ Grid cell picks (ticket 26/11/20 COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR): the language-neutral fixture
 * `🖱️ui/🧪️tests/🧫️fixtures/📊️table-picks` drives a table bound to a selection domain through pointer and keyboard
 * gestures and compares the `interactionSelect` intents it emits; Testing Library's role queries are the third-party oracle
 * for the grid's accessibility tree (`aria-selected` on every pickable cell, `aria-multiselectable` on the grid). */
export async function registerTests1(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: any, source: TestSource): Promise<void> {
  const { UiDocumentStore, UiNodeView, tableWindowStepCellV1, tablePickRectangleV1 } = dependencies;
  const { describe, expect, it, afterEach } = vitest;

  const { cleanup, fireEvent, render, screen } = await import("@semio-tech/ui-react/test");
  const { createElement } = await import("react");
  const { readFileSync } = await import("node:fs");
  const { dirname, join } = await import("node:path");
  const { fileURLToPath } = await import("node:url");
  const { UiPresenceOverlayContext } = await import("../../👥️presence-overlay/🟦️.ts");

  const fixture = JSON.parse(readFileSync(join(dirname(fileURLToPath(source.url)), "../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/📊️table-picks/🔣️.json"), "utf8"));

  const layout = { kind: "stack", axis: "vertical", gap: "none", padding: { all: "none" }, align: "stretch", justify: "start", grow: false, wrap: false };
  const record = (id: number, key: string, component: any, children: number[] = [], bindings: any[] = []) => ({ id, key, component, layout, style: {}, activity: "idle", disabled: false, transition: null, accessibility: {}, bindings, menu: null, children });

  function documentSnapshot() {
    const surface = "panel:table-picks";
    const select = { trigger: "activate", action: { scope: fixture.controller, name: fixture.verb, version: 1 }, args: { domainId: fixture.domain }, capability: null };
    const table = record(0, "grid", { type: "table", label: "Sheet1", columns: fixture.columns, interactionDomain: fixture.domain, granularity: fixture.granularity, window: { total: fixture.rows.length, offset: 0, rowExtent: "standard" } }, fixture.rows.map((_: unknown, index: number) => index + 1), [select]);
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
          else fireEvent.keyDown(cellOf(step.cell), { key: step.key, ...modifiers });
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
