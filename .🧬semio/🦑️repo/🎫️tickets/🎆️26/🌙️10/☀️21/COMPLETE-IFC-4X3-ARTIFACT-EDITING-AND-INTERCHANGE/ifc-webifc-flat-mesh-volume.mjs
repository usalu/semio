/** 🧊 Measures a single WebIFC flat-mesh part in physical coordinates. */
import assert from "node:assert/strict";

export function measureWebIfcFlatMeshVolume(api, model, hostId) {
  const mesh = api.GetFlatMesh(model, hostId);
  assert.equal(mesh.geometries.size(), 1);
  const part = mesh.geometries.get(0);
  const geometry = api.GetGeometry(model, part.geometryExpressID);
  try {
    const vertices = api.GetVertexArray(geometry.GetVertexData(), geometry.GetVertexDataSize());
    const indices = api.GetIndexArray(geometry.GetIndexData(), geometry.GetIndexDataSize());
    const transform = part.flatTransformation;
    const point = index => {
      const [x, y, z] = vertices.subarray(6 * index, 6 * index + 3);
      return [0, 1, 2].map(axis => transform[axis + 12] + x * transform[axis] + y * transform[axis + 4] + z * transform[axis + 8]);
    };
    let volume = 0;
    for (let index = 0; index < indices.length; index += 3) {
      const [a, b, c] = [indices[index], indices[index + 1], indices[index + 2]].map(point);
      volume += (a[0] * (b[1] * c[2] - b[2] * c[1]) + a[1] * (b[2] * c[0] - b[0] * c[2]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6;
    }
    return Math.abs(volume);
  } finally { geometry.delete(); }
}
