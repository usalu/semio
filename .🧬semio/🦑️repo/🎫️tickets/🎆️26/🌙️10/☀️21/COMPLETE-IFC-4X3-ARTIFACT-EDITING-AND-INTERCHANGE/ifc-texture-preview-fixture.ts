import { readFile } from "node:fs/promises";
import { ifcReal, parseIfc4x3Step, writeIfc4x3Step } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import type { IfcValue } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import colors from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/🧪️tests/texture-compose-cases.json";
import vector from "./ifc-texture-preview.json";

const aggregate = (value: IfcValue[]): IfcValue => ({ kind: "aggregate", value });
const rows = (items: number[][], convert: (value: number) => IfcValue) => aggregate(items.map(row => aggregate(row.map(convert))));
const integer = (value: number): IfcValue => ({ kind: "integer", value: BigInt(value) });
const reference = (value: bigint): IfcValue => ({ kind: "reference", value });
const string = (value: string): IfcValue => ({ kind: "string", value });
const unset: IfcValue = { kind: "unset" };

/** 🖼️ An IFC type map with two triangles and four distinguishable texture corners. */
export async function makeIfcTexturePreviewFixture({ placed = false, preserveTransform = false } = {}): Promise<Buffer> {
  const snapshot = await parseIfc4x3Step(await readFile(vector.fixture, "utf8"));
  const args = (id: bigint) => snapshot.entities.find(entity => entity.id === id)!.args;
  const triangles = args(48n);
  args(49n)[0] = rows([[-24, -24, 0], [24, -24, 0], [24, 24, 0], [-24, 24, 0]], ifcReal);
  triangles[1] = { kind: "unset" };
  triangles[2] = { kind: "enum", value: "F" };
  triangles[3] = rows([[1, 2, 3], [1, 3, 4]], integer);
  triangles[4] = { kind: "unset" };
  args(51n)[3] = rows([[1, 2, 4], [1, 4, 3]], integer);
  args(52n)[1] = { kind: "enum", value: "BOTH" };
  args(53n)[0] = rows(colors.rawUV, ifcReal);
  const texture = args(57n);
  if (!preserveTransform) texture[3] = { kind: "unset" };
  texture[5] = integer(2);
  texture[6] = integer(2);
  texture[8] = aggregate(colors.pixels.map(value => ({ kind: "binary", value })));
  if (placed) snapshot.entities.push(
    { id: 1001n, name: "IFCBUILDINGELEMENTPROXY", args: [string("0TEXTUREPANEL000000001"), unset, string("Textured panel"), unset, unset, reference(1003n), reference(1002n), unset, { kind: "enum", value: "NOTDEFINED" }] },
    { id: 1002n, name: "IFCPRODUCTDEFINITIONSHAPE", args: [unset, unset, aggregate([reference(46n)])] },
    { id: 1003n, name: "IFCLOCALPLACEMENT", args: [unset, reference(45n)] },
  );
  return Buffer.from(await writeIfc4x3Step(snapshot));
}
