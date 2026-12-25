"""🖥️ Renderer side of the first screen: gridlines, a sheet without a fixed end, no window range for people, AutoSum and merge in the formula row, and the selects of the quick actions."""
R = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧮️cell-grid/"
U = "🧰️framework/🔨️modules/🖱️ui/"

r = R + "🧾️description/🟦️.ts"
edit(r, """  readonly summary: string | null;
};""", """  readonly summary: string | null;
  /** #️⃣ Whether the sheet view shows its gridlines. */
  readonly gridLines: boolean;
  /** 📐️ The rows and columns a click on a whole column or row selects, and the last the sheet has; `null` for a table that ends where it ends. */
  readonly extent: GridSize | null;
  readonly limits: GridSize | null;
};""")
edit(r, """  const outline = numbers(args.outline);
  return {""", """  const outline = numbers(args.outline);
  const bounds = numbers(args.bounds);
  return {
    gridLines: args.gridLines !== false,
    extent: bounds.length === 4 ? { rows: bounds[0]!, columns: bounds[1]! } : null,
    limits: bounds.length === 4 ? { rows: bounds[2]!, columns: bounds[3]! } : null,""")

r = R + "🟦️.ts"
edit(r, """export function tableGridSumV1(active: GridPosition, numeric: (position: GridPosition) => boolean, column: (index: number) => string): string {""", """export function tableGridSumV1(active: GridPosition, numeric: (position: GridPosition) => boolean, column: (index: number) => string, aggregate: string = "SUM"): string {""")
edit(r, """  if (top < active.row) return `=SUM(${column(active.column)}${top + 1}:${column(active.column)}${active.row})`;""", """  if (top < active.row) return `=${aggregate}(${column(active.column)}${top + 1}:${column(active.column)}${active.row})`;""")
edit(r, """  return left < active.column ? `=SUM(${column(left)}${active.row + 1}:${column(active.column - 1)}${active.row + 1})` : "=SUM()";""", """  return left < active.column ? `=${aggregate}(${column(left)}${active.row + 1}:${column(active.column - 1)}${active.row + 1})` : `=${aggregate}()`;""")
append(r, """
/** ∑️ The functions the AutoSum control offers, by the names a formula stores. */
export const TABLE_GRID_AGGREGATES = ["SUM", "AVERAGE", "COUNT", "MAX", "MIN"] as const;

/** 🔭️ The extent a table that shows `shown` lines grows to so that `active` keeps lines after it, up to `limits`; `null` while it has them. */
export function tableGridReachV1(active: GridPosition, shown: GridSize, limits: GridSize): GridSize | null {
  const rows = active.row < shown.rows - 2 ? shown.rows : Math.max(shown.rows, Math.min(limits.rows, active.row + 3));
  const columns = active.column < shown.columns - 1 ? shown.columns : Math.max(shown.columns, Math.min(limits.columns, active.column + 3));
  return rows === shown.rows && columns === shown.columns ? null : { rows, columns };
}
""")

r = R + "🖼️view/🟦️.tsx"
edit(r, """  const [reach, setReach] = useState(0);
  const total = Math.max(reach, """, """  const [reach, setReach] = useState<GridSize>({ rows: 0, columns: 0 });
  const total = Math.max(reach.rows, """)
edit(r, """  const columnTotal = frozenColumns + (columnWindow ? Math.max(columns.length - frozenColumns, Math.floor(columnWindow.total)) : columns.length - frozenColumns);""", """  const columnTotal = Math.max(reach.columns, frozenColumns + (columnWindow ? Math.max(columns.length - frozenColumns, Math.floor(columnWindow.total)) : columns.length - frozenColumns));""")
edit(r, """  const surfaceRef = useRef<HTMLDivElement | null>(null);""", """  const sheetSize = layout?.limits ?? size;
  const whole = { rows: layout?.extent?.rows ?? total, columns: layout?.extent?.columns ?? columnTotal };
  const lined = layout?.gridLines !== false;
  const surfaceRef = useRef<HTMLDivElement | null>(null);""")
edit(r, """  const painterLabel = useLabel("ui.host.tableGridFormatPainter");""", """  const painterLabel = useLabel("ui.host.tableGridFormatPainter");
  const autoSumLabel = useLabel("ui.host.tableGridAutoSum");
  const mergeLabel = useLabel("ui.host.tableGridMerge");
  const unmergeLabel = useLabel("ui.host.tableGridUnmerge");""")
edit(r, """    if ((entries.busy || entries.sending || pending !== null) && next.active.row >= total - 2) setReach(next.active.row + 3);""", """    if (layout?.limits || entries.busy || entries.sending || pending !== null) {
      const grown = tableGridReachV1(next.active, { rows: total, columns: columnTotal }, layout?.limits ?? { rows: Number.MAX_SAFE_INTEGER, columns: columnTotal });
      if (grown) setReach(grown);
    }""")
edit(r, """  const anchorOf = (position: GridPosition) => {""", """  useEffect(() => {
    if (reach.rows > 0) reveal(selection.focus);
  }, [reach]);
  const anchorOf = (position: GridPosition) => {""")
edit(r, """  const selectRows = (from: number, to: number) => span({ row: from, column: 0 }, { row: to, column: columnTotal - 1 }, { row: from, column: selection.active.column });
  const selectColumns = (from: number, to: number) => span({ row: 0, column: from }, { row: total - 1, column: to }, { row: selection.active.row, column: from });
  const pointRows = (index: number, gesture: GridAreaGesture) => point({ anchor: { row: index, column: 0 }, focus: { row: index, column: columnTotal - 1 },""", """  const selectRows = (from: number, to: number) => span({ row: from, column: 0 }, { row: to, column: whole.columns - 1 }, { row: from, column: selection.active.column });
  const selectColumns = (from: number, to: number) => span({ row: 0, column: from }, { row: whole.rows - 1, column: to }, { row: selection.active.row, column: from });
  const pointRows = (index: number, gesture: GridAreaGesture) => point({ anchor: { row: index, column: 0 }, focus: { row: index, column: whole.columns - 1 },""")
edit(r, """  const pointColumns = (index: number, gesture: GridAreaGesture) => point({ anchor: { row: 0, column: index }, focus: { row: total - 1, column: index },""", """  const pointColumns = (index: number, gesture: GridAreaGesture) => point({ anchor: { row: 0, column: index }, focus: { row: whole.rows - 1, column: index },""")
edit(r, """  const selectAll = () => span({ row: 0, column: 0 }, { row: total - 1, column: columnTotal - 1 }, selection.active);""", """  const selectAll = () => span({ row: 0, column: 0 }, { row: whole.rows - 1, column: whole.columns - 1 }, selection.active);""")
edit(r, """    const result = tableGridEdgeV1(state, filled, size, data, (index) => lines.size(index) > 0);""", """    const result = tableGridEdgeV1(state, filled, sheetSize, data, (index) => index >= lines.total || lines.size(index) > 0);""")
edit(r, """    const whole = axis === "rows" ? rect.left === 0 && rect.right === columnTotal - 1 : rect.top === 0 && rect.bottom === total - 1;
    if (index === undefined) return [from, to];
    return owned && whole && index >= from && index <= to ? [from, to] : [index, index];""", """    const across = axis === "rows" ? rect.left === 0 && rect.right >= whole.columns - 1 : rect.top === 0 && rect.bottom >= whole.rows - 1;
    if (index === undefined) return [from, to];
    return owned && across && index >= from && index <= to ? [from, to] : [index, index];""")
edit(r, """    const reference = defined ? null : tableGridReferenceV1(text, size);""", """    const reference = defined ? null : (tableGridReferenceV1(text, size) ?? tableGridReferenceV1(text, sheetSize));""")
edit(r, """  const resizer = (axis: "rows" | "columns", index: number, label: string) => {""", """  const autoSum = (aggregate: string, serial: number) => {
    const text = tableGridSumV1(selection.active, (position) => styleAt(position)?.figure !== undefined, tableGridColumnNameV1, aggregate);
    setOwned(true);
    setSeed({ text, serial });
    setEditingIn("cell");
    setMode("enter");
    wantFocus.current = true;
    reveal(selection.active);
  };
  const resizer = (axis: "rows" | "columns", index: number, label: string) => {""")
edit(r, """            {painterLabel}
          </button>
""", """            {painterLabel}
          </button>
          {compact || !tools ? null : (
            <>
              <select data-table-autosum="" aria-label={autoSumLabel} title={autoSumLabel} className="shrink-0 cursor-pointer rounded-sm border border-border bg-background px-single text-2xs text-foreground" value="" disabled={!editBinding} onChange={(event) => autoSum(event.target.value, event.timeStamp)}>
                <option value="" disabled>
                  Σ
                </option>
                {TABLE_GRID_AGGREGATES.map((aggregate) => (
                  <option key={aggregate} value={aggregate}>
                    {aggregate}
                  </option>
                ))}
              </select>
              <button type="button" data-table-merge="" aria-pressed={tools.merged} disabled={!tools.merged && !tools.multiple} className="shrink-0 cursor-pointer rounded-sm border border-border px-single text-2xs disabled:cursor-default disabled:opacity-50" onClick={tools.merged ? tools.unmerge : tools.merge}>
                {tools.merged ? unmergeLabel : mergeLabel}
              </button>
            </>
          )}
""")
edit(r, """logical === frozenColumns - 1 && "border-r border-border", owned""", """"border-r border-border", owned""")
edit(r, """className={cn("relative flex min-w-0 touch-manipulation items-center px-single cursor-cell outline-none [&_input]:h-full", """, """className={cn("relative flex min-w-0 touch-manipulation items-center px-single cursor-cell outline-none [&_input]:h-full", lined && "border-r border-border", """)
edit(r, """role="row" aria-rowindex={index + 2} hidden={height === 0} data-shared-border-frame="" data-shared-border-edges="bottom" className=""", """role="row" aria-rowindex={index + 2} hidden={height === 0} data-shared-border-frame={lined ? "" : undefined} data-shared-border-edges={lined ? "bottom" : undefined} className=""")
edit(r, """className={cn(headerClass, "sticky left-0 z-20 justify-end ui-surface text-2xs text-muted-foreground", """, """className={cn(headerClass, "sticky left-0 z-20 justify-end border-r border-border ui-surface text-2xs text-muted-foreground", """)
edit(r, """<div role="columnheader" aria-colindex={1} className="sticky left-0 z-30 ui-surface">""", """<div role="columnheader" aria-colindex={1} className="sticky left-0 z-30 border-r border-border ui-surface">""")
edit(r, """        <div role="status" aria-live="polite" data-slot="table-window-range">{rowRange} · {columnRange}</div>""", """        {layout?.limits ? null : <div role="status" aria-live="polite" data-slot="table-window-range">{rowRange} · {columnRange}</div>}""")
edit(r, """  tableGridAbsoluteV1, tableGridSumV1, tableGridTodayV1, tableGridKeyV1,""", """  tableGridAbsoluteV1, tableGridSumV1, tableGridTodayV1, tableGridKeyV1, TABLE_GRID_AGGREGATES, tableGridReachV1,""")

r = U + "🌐️i18n/🧩️content-hosts/🟦️.ts"
edit(r, """    tableGridMerge: { label: { normal: "Zellen verbinden", beginner: "Zellen verbinden" } },""", """    tableGridAutoSum: { label: { normal: "AutoSumme", beginner: "AutoSumme" } },
    tableGridMerge: { label: { normal: "Zellen verbinden", beginner: "Zellen verbinden" } },""")
edit(r, """    tableGridMerge: { label: { normal: "Merge cells", beginner: "Merge cells" } },""", """    tableGridAutoSum: { label: { normal: "AutoSum", beginner: "AutoSum" } },
    tableGridMerge: { label: { normal: "Merge cells", beginner: "Merge cells" } },""")
r = U + "🧱️elements/📚️I18n/🟦️.tsx"
edit(r, """      readonly tableGridMerge: UiLabelValue;""", """      readonly tableGridAutoSum: UiLabelValue;
      readonly tableGridMerge: UiLabelValue;""")

