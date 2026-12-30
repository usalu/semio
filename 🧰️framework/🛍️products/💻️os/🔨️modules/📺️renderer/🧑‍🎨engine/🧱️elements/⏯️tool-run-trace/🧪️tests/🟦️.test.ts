import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { ToolRunTraceRecordStore, toolRunTraceCursorViewState } from "../🟦️.tsx";

test("neutral trace owner does not import the 3D scene host or Three UI port", () => {
  const code = readFileSync(new URL("../🟦️.tsx", import.meta.url), "utf8");
  const imports = new Bun.Transpiler({ loader: "tsx" }).scanImports(code).map(row => row.path);
  expect(imports.some(path => /World3dHost|@semio-tech\/ui-react|(?:^|\/)three(?:\/|$)|@react-three/.test(path))).toBe(false);
  expect(new ToolRunTraceRecordStore().size).toBe(0);
  expect(toolRunTraceCursorViewState([])).toEqual({});
});

test("2D and shell projection import the neutral owner directly", () => {
  const paths = ["../../📐️Canvas2dHost/⏯️tool-run-trace/🟦️.tsx", "../../📐️Canvas2dHost/🔤️text-overlay/🟦️.tsx", "../../🏛️ShellHost/🔁️contributions-refresh/🟦️.ts", "../../🖥️Board2dHost/🖱️board-context-menu-and-drop/🟦️.ts"];
  for (const path of paths) {
    const code = readFileSync(new URL(path, import.meta.url), "utf8");
    const imports = new Bun.Transpiler({ loader: path.endsWith(".tsx") ? "tsx" : "ts" }).scanImports(code).map(row => row.path);
    expect(imports.some(value => value.includes("⏯️tool-run-trace/🟦️.tsx") && !value.includes("🌐️World3dHost")), path).toBe(true);
    expect(imports.some(value => value.includes("🌐️World3dHost/⏯️tool-run-trace/🟦️.tsx")), path).toBe(false);
  }
});
