exec(open("apply.py", encoding="utf-8").read())
T = I + "🧪️tests/🧰️first-minutes/🟦️.tsx"
put(T, '''type TestSource = { readonly url: string };

/** 🧰️ What a person meets first: labelled compact panels with a close button, a selected cell that keeps its value, figures the panel
 * holds brought into view. Testing Library's role and label queries are the third-party oracle. */
export async function registerTests1(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: any, _source: TestSource): Promise<void> {
  const { UiDocumentStore, UiNodeView } = dependencies;
  const { describe, expect, it, afterEach } = vitest;
  const { cleanup, fireEvent, render, screen } = await import("@semio-tech/ui-react/test");
  const { createElement, createRef } = await import("react");
  const { GridCellContext } = await import("../../🧮️cell-grid/🧷️context/🟦️.ts");
  const { TableFigureLayer } = await import("../../🧮️cell-grid/🗽️figure-layer/🟦️.tsx");

  const stack = { kind: "stack", axis: "vertical", gap: "none", padding: { all: "none" }, align: "stretch", justify: "start", grow: false, wrap: false };
  const scroll = { kind: "scroll", axes: "vertical", padding: { all: "none" }, sizing: "hug" };
  const record = (id: number, key: string, component: any, children: number[] = [], extra: Record<string, unknown> = {}) => ({ id, key, component, layout: stack, style: {}, activity: "idle", disabled: false, transition: null, accessibility: {}, bindings: [], menu: null, children, ...extra });
  const binding = (trigger: string, name: string) => ({ trigger, action: { scope: "editor", name, version: 1 }, args: {}, capability: null });
  const input = (value: string, presentation?: string) => ({ type: "input", kind: "text", value, placeholder: null, commit: "blur", min: null, max: null, step: null, accept: null, precision: null, snaps: [], presentation });

  function storeOf(nodes: any[]) {
    const store = new UiDocumentStore("window:first-minutes");
    store.loadSnapshot({ surface: "window:first-minutes", revision: 1, root: 0, nodes });
    return store;
  }

  afterEach(() => cleanup());

  describe("first minutes of a spreadsheet", () => {
    it("names every field of a compact panel in sight and closes it from its top", () => {
      const intents: any[] = [];
      const store = storeOf([
        record(0, "region", { type: "container", role: "form", label: "Tool panel" }, [1], { layout: scroll }),
        record(1, "panel", { type: "container", role: "none", label: null }, [2], { bindings: [binding("abort", "drawing-close")] }),
        record(2, "row", { type: "container", role: "none", label: null }, [3, 4]),
        record(3, "title", input("Sales"), [], { accessibility: { label: "Title" } }),
        record(4, "legend", { type: "select", value: "r", items: [{ value: "r", label: "Right" }], placeholder: null }, [], { accessibility: { label: "Legend" } }),
      ]);
      render(createElement(UiNodeView, { store, id: 0, context: { store, onAction: () => {}, onIntent: (intent: any) => { intents.push(intent); } } }));
      const region = screen.getByRole("form", { name: "Tool panel" });
      expect(region.className).toContain("max-h-[25dvh]");
      expect([...region.querySelectorAll("[data-panel-field] > label")].map((label) => label.textContent)).toEqual(["Title", "Legend"]);
      expect(screen.getByLabelText("Title")).toBe(region.querySelector("input"));
      fireEvent.click(region.querySelector<HTMLButtonElement>("[data-panel-close] button")!);
      expect(intents.at(-1).action.name).toBe("drawing-close");
    });

    it("keeps showing a selected cell's value until editing starts", () => {
      const store = storeOf([record(0, "cell", input("=A1+2", ""))]);
      const state = (mode: string) => ({ active: true, mode, seed: null, touch: false, edit: () => {}, surface: "cell", focus: false, shown: "3" });
      const view = (mode: string) => createElement(GridCellContext.Provider, { value: state(mode) as never }, createElement(UiNodeView, { store, id: 0, context: { store, onAction: () => {}, onIntent: () => {} } }));
      const rendered = render(view("select"));
      expect(document.querySelector("input")!.value).toBe("3");
      rendered.rerender(view("edit"));
      expect(document.querySelector("input")!.value).toBe("=A1+2");
    });

    it("marks the figure the panel holds", () => {
      const lines = { offset: (index: number) => index * 20, at: (px: number) => Math.floor(px / 20) };
      const list = { sheet: "rId1", revision: "r1", editable: true, selected: 2, sparks: [], items: [{ id: 1, name: "a", alt: "", at: [0, 0] as const, size: [40, 40] as const }, { id: 2, name: "b", alt: "", at: [0, 900] as const, size: [40, 40] as const }] };
      const scroller = createRef<HTMLDivElement>();
      render(createElement(TableFigureLayer, { record: record(0, "grid", { type: "table" }) as never, store: storeOf([record(0, "cell", input(""))]), list, rows: lines, columns: lines, header: { width: 40, height: 20 }, frozen: { width: 0, height: 0 }, zoom: 1, scroller, onGesture: () => {} }));
      expect([...document.querySelectorAll("figure.ring-2")].map((figure) => figure.getAttribute("data-table-figure"))).toEqual(["2"]);
    });
  });
}
''')
IT = I + "🟦️.tsx"
edit(IT, '  const { registerTests1: registerGridViewTests } = await import("./🧪️tests/🗺️grid-view/🟦️.tsx");', '  const { registerTests1: registerFirstMinutesTests } = await import("./🧪️tests/🧰️first-minutes/🟦️.tsx");\n  await registerFirstMinutesTests(import.meta.vitest, { UiDocumentStore, UiNodeView }, { url: import.meta.url });\n  const { registerTests1: registerGridViewTests } = await import("./🧪️tests/🗺️grid-view/🟦️.tsx");')
