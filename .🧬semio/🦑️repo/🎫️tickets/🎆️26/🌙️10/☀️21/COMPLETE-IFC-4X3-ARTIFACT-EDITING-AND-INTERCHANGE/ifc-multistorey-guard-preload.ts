import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname } from "node:path";
import edits from "./ifc-multistorey-guard-edits.json";
plugin({ name: "ifc-guard-overlay", setup(build) {
  build.onLoad({ filter: /(?:🏗️authoring\/wall|🚪️io\/geometry)\.ts$/ }, async args => {
    const key = args.path.endsWith("/🏗️authoring/wall.ts") ? "wall" : "geometry";
    let source = await readFile(args.path, "utf8");
    for (const [before, after] of edits[key]) {
      if (source.split(before).length !== 2) throw Error("overlay source drift");
      source = source.replace(before, after);
    }
    return { contents: source, loader: "ts", resolveDir: dirname(args.path) };
  });
} });
