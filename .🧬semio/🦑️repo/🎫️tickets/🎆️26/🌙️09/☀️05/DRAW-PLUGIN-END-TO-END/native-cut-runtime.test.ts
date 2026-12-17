import { expect, test } from "bun:test";
import { join } from "node:path";
import { readFileSync } from "node:fs";

const root = process.cwd();
const { sourceCutProductsRootV1 } = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts"));
const { requireComponentSourceV1 } = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🧭️authority/🟦️.ts"));

test("separates exact source-cut product roots", () => {
  const products = join(root, ".cache", "cut-test-products");
  const first = sourceCutProductsRootV1(products, { version: 1, sourceDigest: "a".repeat(64) });
  const second = sourceCutProductsRootV1(products, { version: 1, sourceDigest: "b".repeat(64) });
  expect(first).not.toBe(second);
  expect(first).toBe(join(products, "c", "a".repeat(64)));
  expect(() => sourceCutProductsRootV1(products, { version: 1, sourceDigest: "fake" })).toThrow();
});

test("refuses a fabricated prepared source cut", () => {
  expect(() => requireComponentSourceV1({ preparedCut: {} } as never, {} as never, {} as never)).toThrow();
});

test("draft matches the current native runtime and parses as TypeScript", () => {
  const module = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/📦️modules/🟦️.ts");
  const original = readFileSync(module, "utf8").split("\n");
  const patch = readFileSync(join(import.meta.dir, "native-cut-runtime.DRAFT.patch"), "utf8").split("\n");
  const output: string[] = [];
  let position = 0;
  for (let i = 2; i < patch.length;) {
    if (!patch[i]) { i++; continue; }
    const header = /^@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@/.exec(patch[i++]!);
    if (!header) throw Error("Invalid patch hunk");
    const start = Number(header[1]) - 1;
    output.push(...original.slice(position, start));
    position = start;
    while (i < patch.length && !patch[i]!.startsWith("@@ ")) {
      const line = patch[i++]!;
      if (!line && i === patch.length) break;
      const kind = line[0], text = line.slice(1);
      if (kind === " " || kind === "-") {
        expect(original[position++]).toBe(text);
      }
      if (kind === " " || kind === "+") output.push(text);
      else if (kind !== "-") throw Error("Invalid patch row");
    }
  }
  output.push(...original.slice(position));
  expect(() => new Bun.Transpiler({ loader: "ts" }).transformSync(output.join("\n"))).not.toThrow();
});
