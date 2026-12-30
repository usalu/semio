import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const root = new URL("../../../../../../../", import.meta.url);
const read = p => readFileSync(new URL(p, root), "utf8");
test("renderer boot retains separate static host reexport paths", () => {
 const base = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/";
 const boot = read("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🟦️.ts");
 const barrel = read(base + "🟦️.tsx"); const scene = read(base + "🌍️scene-and-world-hosts/🟦️.ts"); const board = read(base + "🖥️board-ink-and-feed-hosts/🟦️.ts");
 assert.match(boot, /import\("@semio-tech\/framework-renderer-react"\)/);
 assert.match(barrel, /export \* from "\.\/🌍️scene-and-world-hosts/);
 assert.match(barrel, /export \* from "\.\/🖥️board-ink-and-feed-hosts/);
 for (const host of ["Canvas2dHost", "Paint2dHost", "NodeGraphHost"]) assert.match(scene, new RegExp("import .*\\b" + host + "\\b"));
 assert.match(board, /import .*\bBoard2dHost\b/);
});
