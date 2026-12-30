/** 🧰 Applies the door deletion candidate to the normal notebook test entry. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname } from "node:path";
import changes from "./ifc-door-filling-delete-patch.json";
import common from "./ifc-opening-fillings-ui-patch.json";
const patches = process.env.IFC_TEST_OPENING_FILLING === "window" ? [...changes, ...common.deletion] : changes;

Bun.plugin({ name: "door-filling-deletion", setup(builder) {
  builder.onLoad({ filter: /delete-occurrence\.ts$/u }, async ({ path }) => {
    let source = await readFile(path, "utf8");
    for (const [before, after] of patches) {
      assert.equal(source.split(before!).length, 2, before);
      source = source.replace(before!, after!);
    }
    return { contents: source, loader: "ts", resolveDir: dirname(path) };
  });
} });
