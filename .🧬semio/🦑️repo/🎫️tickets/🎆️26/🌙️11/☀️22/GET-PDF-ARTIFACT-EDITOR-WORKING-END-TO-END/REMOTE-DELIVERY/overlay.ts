/** 🪞️ Serves the patched text for every live module the patch changes, so tests on copies see one patched tree: `OVERLAY=<patched root>`. */
import { plugin } from "bun";
import { existsSync, readFileSync } from "node:fs";
const live = "/Users/ueli/Documents/semio", patched = process.env.OVERLAY!;
plugin({ name: "overlay", setup(build) { build.onLoad({ filter: /\/semio\/🧰️framework\/.*\.tsx?$/ }, ({ path }) => {
  const other = patched + path.slice(live.length);
  return { contents: readFileSync(path.startsWith(live) && existsSync(other) ? other : path, "utf8"), loader: path.endsWith("x") ? "tsx" : "ts" };
}); } });
