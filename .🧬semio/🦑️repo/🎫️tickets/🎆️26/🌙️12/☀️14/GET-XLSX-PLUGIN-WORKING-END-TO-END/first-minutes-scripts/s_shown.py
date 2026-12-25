exec(open("apply.py", encoding="utf-8").read())
C = I + "🧮️cell-grid/🧷️context/🟦️.ts"
edit(C, "  readonly commit?: (text: string) => void;\n};", "  readonly commit?: (text: string) => void;\n  /** 👁️ The text the grid's own data shows for this cell; a selected cell keeps showing it until editing starts, whatever its editor has read so far. */\n  readonly shown?: string;\n};")
V = I + "🧮️cell-grid/🖼️view/🟦️.tsx"
edit(V, "<GridCellContext.Provider value={active ? current : { ...inactive,", "<GridCellContext.Provider value={active ? { ...current, shown: packed ? value : undefined } : { ...inactive,")
IV = I + "✍️input-views/🟦️.tsx"
edit(IV, "const idlePresentation = !inBar && !editing && (!commitOnBlur || draft === published) ? component.presentation : null;", "const idlePresentation = !inBar && !editing && (!commitOnBlur || draft === published) ? (selecting && cell.shown) || component.presentation : null;")
