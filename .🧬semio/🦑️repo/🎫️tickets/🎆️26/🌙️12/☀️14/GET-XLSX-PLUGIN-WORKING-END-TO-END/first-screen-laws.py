"""⚖️ Laws of the spreadsheet frame in the cell grid: gridlines, a sheet without a fixed end, AutoSum and merge, no window range for people."""
r = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/🗺️grid-view/🟦️.tsx"
edit(r, """  function mount() {""", """  function mount(extra: Record<string, unknown> = {}) {""")
edit(r, """binding("delta", "set-grid-view", view)]);""", """binding("delta", "set-grid-view", { ...view, ...extra })]);""")
edit(r, """    it("fires the abort binding of a dismissible region on Escape", () => {""", """    const bounds = [2, 3, 1048576, 16384];
    const lined = (element: Element) => element.classList.contains("border-r");

    it("separates columns and rows unless the sheet view hides its gridlines", () => {
      mount();
      expect([lined(cellOf("rId1!B1")), lined(screen.getAllByRole("columnheader")[2]!), lined(screen.getAllByRole("rowheader")[0]!)]).toEqual([true, true, true]);
      expect(cellOf("rId1!B1").closest('[role="row"]')!.getAttribute("data-shared-border-edges")).toBe("bottom");
      cleanup();
      mount({ gridLines: false });
      expect([lined(cellOf("rId1!B1")), lined(screen.getAllByRole("columnheader")[2]!)]).toEqual([false, true]);
      expect(cellOf("rId1!B1").closest('[role="row"]')!.hasAttribute("data-shared-border-edges")).toBe(false);
    });

    it("reaches XFD1048576 from the name box and counts no window for people", () => {
      const intents = mount({ bounds });
      expect(document.querySelector('[data-slot="table-window-range"]')).toBeNull();
      fireEvent.change(nameBox(), { target: { value: "XFD1048576" } });
      fireEvent.keyDown(nameBox(), { key: "Enter" });
      expect(nameBox().getAttribute("aria-invalid")).toBeNull();
      expect(JSON.parse(last(intents, "interactionSelect").input.targets)[0].id).toBe("range:1048575:16383:1048575:16383:sheet-grid:rId1!A1");
      const grid = screen.getByRole("grid", { name: "Sheet1" });
      expect([grid.getAttribute("aria-rowcount"), grid.getAttribute("aria-colcount")]).toEqual(["1048577", "16385"]);
    });

    it("keeps the window range of a table that ends where it ends", () => {
      mount();
      expect(document.querySelector('[data-slot="table-window-range"]')).not.toBeNull();
    });

    it("offers merge and AutoSum in the formula row", () => {
      mount({ bounds });
      expect(screen.getByRole<HTMLButtonElement>("button", { name: "Merge cells" }).disabled).toBe(true);
      fireEvent.mouseDown(cellOf("rId1!B1"), { button: 0 });
      fireEvent.mouseDown(cellOf("rId1!C1"), { button: 0, shiftKey: true });
      expect(screen.getByRole<HTMLButtonElement>("button", { name: "Merge cells" }).disabled).toBe(false);
      expect([...screen.getByRole("combobox", { name: "AutoSum" }).querySelectorAll("option")].map((option) => option.value)).toEqual(["", "SUM", "AVERAGE", "COUNT", "MAX", "MIN"]);
    });

    it("fires the abort binding of a dismissible region on Escape", () => {""")

r = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧮️cell-grid/🧪️tests/⌨️excel-keys.test.ts"
edit(r, """tableGridKeyV1, tableGridSumV1,""", """tableGridKeyV1, tableGridReachV1, tableGridSumV1, TABLE_GRID_AGGREGATES,""")
append(r, """
describe("a sheet without a fixed end", () => {
  const limits = { rows: 1048576, columns: 16384 };
  test("grows only when the active cell comes to its end, and stops at XFD1048576", () => {
    const shown = { rows: 50, columns: 11 };
    expect(tableGridReachV1({ row: 10, column: 3 }, shown, limits)).toBe(null);
    expect(tableGridReachV1({ row: 49, column: 10 }, shown, limits)).toEqual({ rows: 52, columns: 13 });
    expect(tableGridReachV1({ row: 1048575, column: 16383 }, shown, limits)).toEqual(limits);
  });
  test("every AutoSum function takes the numbers above", () => {
    const numeric = (position: { row: number }) => position.row >= 1;
    expect(TABLE_GRID_AGGREGATES.map((name) => tableGridSumV1({ row: 3, column: 0 }, numeric, () => "A", name))).toEqual(["=SUM(A2:A3)", "=AVERAGE(A2:A3)", "=COUNT(A2:A3)", "=MAX(A2:A3)", "=MIN(A2:A3)"]);
  });
});
""")

r = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧮️cell-grid/🧰️bar/🟦️.tsx"
edit(r, """    [useLabel("ui.host.tableGridMerge"), tools.merge, !tools.multiple],
    [useLabel("ui.host.tableGridUnmerge"), tools.unmerge, !tools.merged],
  ];""", """    ...(compact
      ? ([
          [mergeLabel, tools.merge, !tools.multiple],
          [unmergeLabel, tools.unmerge, !tools.merged],
        ] as const)
      : []),
  ];""")
edit(r, """  const zoom = useLabel("ui.host.tableGridZoom");
""", """  const zoom = useLabel("ui.host.tableGridZoom");
  const mergeLabel = useLabel("ui.host.tableGridMerge");
  const unmergeLabel = useLabel("ui.host.tableGridUnmerge");
""")
