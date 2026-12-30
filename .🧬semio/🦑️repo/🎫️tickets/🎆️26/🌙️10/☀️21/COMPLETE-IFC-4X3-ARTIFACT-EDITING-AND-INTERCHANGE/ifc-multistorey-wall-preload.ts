import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import edits from "./ifc-multistorey-wall-edits.json";
plugin({ name: "ifc-wall-ticket-overlay", setup(build) {
  build.onLoad({ filter: /🏗️authoring\/wall\.ts$/ }, async args => {
    let source = await readFile(args.path, "utf8");
    for (const [before, after] of edits) {
      if (source.split(before).length !== 2) throw Error("overlay source drift");
      source = source.replace(before, after);
    }
    return { contents: source, loader: "ts", resolveDir: new URL(".", "file://" + args.path).pathname };
  });
} });
