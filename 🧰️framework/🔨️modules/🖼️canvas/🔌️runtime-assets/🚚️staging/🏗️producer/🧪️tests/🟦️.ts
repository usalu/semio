import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { join, relative, resolve } from "node:path";
import fixture from "../../🧪️tests/🔣️.json" with { type: "json" };
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };
import { canvasRuntimeAssetRequestV1 } from "../🟦️.ts";

test("the producer carries the original control and schema-declared asset trees", () => {
  const database = new Database(":memory:"), validate = new Ajv({ strict: true }).compile(schema);
  const workspace = resolve("/workspace"), products = resolve("/products"), invocation = {}, phase = {};
  try {
    for (const mode of fixture.modes) {
      expect(validate({ version: fixture.version, mode })).toBe(true);
      const request = canvasRuntimeAssetRequestV1(workspace, invocation as never, phase as never, mode as "prototype" | "release");
      expect(request.workspace).toBe(workspace); expect(request.invocation).toBe(invocation); expect(request.phase).toBe(phase); expect(request.mode).toBe(mode);
      const trees = request.trees(products);
      expect(trees.map(tree => relative(join(products, fixture.namespace, mode), tree.root).replaceAll("\\", "/"))).toEqual(fixture.trees);
      for (const tree of trees) {
        expect(tree.files.length).toBeGreaterThan(0);
        for (const file of tree.files) expect((database.query("select instr(?1, '..') = 0 and length(?1) > 0 as valid").get(file.source) as {valid:number}).valid).toBe(1);
      }
    }
  } finally { database.close(); }
});
