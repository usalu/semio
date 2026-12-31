/** 🧪️ Checks certified box tessellation from neutral mesh cases. */
import { expect, test } from "bun:test";
import { BoxGeometry, Vector3 } from "three";
import { coversBox } from "../📦️box-mesh/🟦️.ts";
import type { CutPoint } from "../🟦️.ts";
import fixture from "./box.json";

type Triangle = [CutPoint, CutPoint, CutPoint];

function triangles(size: CutPoint, divisions: CutPoint): Triangle[] {
  const box = new BoxGeometry(...size, ...divisions).translate(size[0] / 2, size[1] / 2, size[2] / 2);
  const position = box.getAttribute("position"), index = box.index!;
  const point = (at: number) => new Vector3().fromBufferAttribute(position, index.getX(at)).toArray();
  const result = Array.from({ length: index.count / 3 }, (_, at): Triangle => [point(3 * at), point(3 * at + 1), point(3 * at + 2)]);
  box.dispose();
  return result;
}

for (const sample of fixture.examples) test(sample.name, () => {
  const size: CutPoint = [fixture.size[0]!, fixture.size[1]!, fixture.size[2]!];
  const mesh = triangles(size, [sample.divisions[0]!, sample.divisions[1]!, sample.divisions[2]!]);
  if (sample.edit === "reorder") mesh.reverse();
  if (sample.edit === "remove") mesh.pop();
  if (sample.edit === "duplicate") mesh[0] = mesh[1]!;
  if (sample.edit === "flip") mesh[0] = [mesh[0]![0], mesh[0]![2], mesh[0]![1]];
  if (sample.edit === "move") {
    const [[x, y, z], b, c] = mesh[0]!;
    mesh[0] = [[x + 0.125, y + 0.125, z + 0.125], b, c];
  }
  if (sample.edit === "collapse") mesh[0] = [mesh[0]![1], mesh[0]![1], mesh[0]![2]];
  const check = coversBox(size, mesh);
  let result = check.next();
  while (!result.done) result = check.next();
  expect(result.value).toBe(sample.accepted);
  if (sample.accepted) {
    const [x, y, z] = size;
    const vectors = mesh.map((triangle) => triangle.map(point => new Vector3(...point)));
    const volume = vectors.reduce((sum, [a, b, c]) => sum + a!.dot(b!.clone().cross(c!)) / 6, 0);
    const area = vectors.reduce((sum, [a, b, c]) => sum + b!.clone().sub(a!).cross(c!.clone().sub(a!)).length() / 2, 0);
    expect(volume).toBeCloseTo(x * y * z);
    expect(area).toBeCloseTo(2 * (x * y + x * z + y * z));
  }
});
