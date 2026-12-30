import { editWitnessCompleteV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🟦️.ts";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./ifc-edit-witness.schema.json";
import { ifcEditCheckpointsV1 } from "./ifc-edit-witness";
const stages = ["initial", "after-a", "after-b", "after-a-undo", "after-b-undo", "after-b-redo", "reload"];
const names = ["Original", "A", "B", "B", "Original", "B", "B"];
const good = () => ({ spaceId: "space", documentId: "document", globalId: "0BBBBBBBBBBBBBBBBBBBBB", baseline: "Original", authoredA: "A", authoredB: "B", rows: stages.map((stage, i) => ({ stage, spaceId: "space", documentId: "document", a: { globalId: "0BBBBBBBBBBBBBBBBBBBBB", kind: "IFCWALL", name: names[i] }, b: { globalId: "0BBBBBBBBBBBBBBBBBBBBB", kind: "IFCWALL", name: names[i] } })) });
test("IFC checkpoint schema and semantic law reject mismatches", () => {
  const validate = new Ajv().compile(schema);
  const a = good(); expect(validate(a)).toBe(true); expect(ifcEditCheckpointsV1(a)).toBe(true); expect(editWitnessCompleteV1(a.rows, a.spaceId, a.documentId)).toBe(true);
  for (const change of [(x: any) => x.rows[1].b.name = "Original", (x: any) => x.rows[2].a.globalId = "1BBBBBBBBBBBBBBBBBBBBB", (x: any) => x.rows[4].documentId = "other", (x: any) => x.rows.reverse(), (x: any) => x.authoredB = "A", (x: any) => x.rows.pop()]) {
    const x = good(); change(x); expect(ifcEditCheckpointsV1(x)).toBe(false);
  }
  const invalid = good(); (invalid.rows[0].a as any).kind = "IFCDOOR"; expect(validate(invalid)).toBe(false);
});
