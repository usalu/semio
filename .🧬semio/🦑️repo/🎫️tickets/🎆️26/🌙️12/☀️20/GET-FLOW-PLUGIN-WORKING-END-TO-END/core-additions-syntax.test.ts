/** 🧪️ The edited canvas modules parse and their relative imports resolve. */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { expect, it } from "bun:test";

const E = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph";

it("parses and resolves", () => {
  for (const file of ["🟦️.tsx", "🗂️cluster-level/🧭️path-bar/🟦️.tsx", "🗒️annotations/🪝️canvas/🟦️.tsx", "🗒️annotations/🖱️layer/🟦️.tsx", "📺️displays/🖱️layer/🟦️.tsx", "📋️templates/🟦️.ts", "../../../../../../../🔨️modules/🖱️ui/🎬️scene/🕸️node-graph/🟦️.ts"]) {
    const path = join(E, file);
    const scanner = new Bun.Transpiler({ loader: file.endsWith("x") ? "tsx" : "ts" });
    for (const found of scanner.scanImports(readFileSync(path, "utf8"))) if (found.path.startsWith(".")) expect(() => readFileSync(join(dirname(path), found.path)), `${file} -> ${found.path}`).not.toThrow();
  }
});
