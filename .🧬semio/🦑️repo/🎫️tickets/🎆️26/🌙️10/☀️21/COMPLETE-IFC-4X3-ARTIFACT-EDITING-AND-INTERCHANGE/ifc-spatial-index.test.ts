import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { parseIfc4x3Step } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import { inspectSpatialIndex } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/spatial-index.ts";
import vector from "./ifc-spatial-index.json";

const root = process.env.IFC_POC_TEST_DIR;
if (!root) throw new Error("Set IFC_POC_TEST_DIR to the built IFC editor.");
const sample = await readFile(join(root, "wall.ifc"), "utf8");

test("the model hierarchy preserves each occurrence and severs ambiguous or cyclic links", async () => {
  const text = sample.replace(/ENDSEC;\nEND-ISO/u, vector.additions.join("\n") + "\nENDSEC;\nEND-ISO");
  const snapshot = await parseIfc4x3Step(text);
  const index = await inspectSpatialIndex(snapshot, {});
  expect([...index.childrenById]).toEqual(vector.children);
  expect(index.parentById.get("16")).toBe("8");
  expect(index.parentById.get("51")).toBe("50");
  expect(index.parentById.size).toBe(7);
  await expect(inspectSpatialIndex(snapshot, { signal: AbortSignal.abort() })).rejects.toThrow();
});
