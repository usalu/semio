import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";

const {document, cases} = JSON.parse(readFileSync(new URL("./gis-terrain-mesh-fixture.json", import.meta.url), "utf8"));
const vector = {type: "array", items: {type: "number"}};
const validate = new Ajv().compile({
  type: "object", required: ["schema", "mesh"],
  properties: {schema: {const: "mesh.document"}, mesh: {
    type: "object", required: ["positions", "normals", "uvs", "indices"],
    properties: {positions: vector, normals: vector, uvs: vector,
      indices: {type: "array", minItems: 3, items: {type: "integer", minimum: 0}}}
  }}
});
for (const row of cases) {
  const mesh = {...document.mesh, ...row.mesh};
  const candidate = {schema: row.schema ?? document.schema, mesh};
  const vertices = mesh.positions.length / 3;
  const triangles = mesh.indices.length / 3;
  const accepted = validate(candidate) &&
    Number.isInteger(vertices) && vertices >= 3 && Number.isInteger(triangles) &&
    mesh.normals.length / 3 === vertices && mesh.uvs.length / 2 === vertices &&
    Math.max(...mesh.indices) < vertices;
  assert.equal(accepted, row.vertices !== undefined, row.name);
  if (accepted) assert.deepEqual({vertices, triangles}, {vertices: row.vertices, triangles: row.triangles}, row.name);
}
console.log(`Terrain mesh oracle passed ${cases.length} cases`);
