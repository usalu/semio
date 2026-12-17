/** 📐️ Check a browser STL download against the authored Box Fillet fixture. */
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import fixture from "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/📐️box-fillet-preview/🧪️tests/🧫️fixtures/🧩️example/🔣️.json" with { type: "json" };

export function verifyBoxFilletStl(filename: string, bytes: ArrayBuffer) {
  if (!filename.toLowerCase().endsWith(".stl") || bytes.byteLength < 1000) throw new Error("Expected a non-empty STL export");
  let triangles = new DataView(bytes).getUint32(80, true);
  if (bytes.byteLength !== 84 + 50 * triangles) {
    const ascii = new TextDecoder().decode(bytes);
    const facets = ascii.match(/^\s*facet normal /gm) ?? [];
    const vertices = ascii.match(/^\s*vertex /gm) ?? [];
    if (!ascii.startsWith("solid ") || !/^endsolid\b/m.test(ascii) || !facets.length || vertices.length !== facets.length * 3) {
      throw new Error("STL has neither valid binary length nor valid ASCII facet counts");
    }
    triangles = facets.length;
  }

  const mesh = new STLLoader().parse(bytes);
  try {
    const positions = mesh.getAttribute("position");
    if (triangles < fixture.expect.minTriangles || positions.count !== triangles * 3 || !positions.array.every(Number.isFinite)) {
      throw new Error("STL does not contain the expected fillet triangles");
    }
    mesh.computeBoundingBox();
    if (!mesh.boundingBox) throw new Error("STL has no geometry bounds");
    const { min, max } = mesh.boundingBox;
    const validBounds = [
      [min.toArray(), fixture.expect.boundingBoxMin],
      [max.toArray(), fixture.expect.boundingBoxMax],
    ].every(([observed, expected]) => observed.every((coordinate, axis) => Math.abs(coordinate - expected[axis]) <= fixture.expect.boundingBoxTolerance));
    if (!validBounds) throw new Error("STL bounds differ from the Box Fillet fixture");
    return { triangles, bounds: [min.toArray(), max.toArray()] };
  } finally {
    mesh.dispose();
  }
}
