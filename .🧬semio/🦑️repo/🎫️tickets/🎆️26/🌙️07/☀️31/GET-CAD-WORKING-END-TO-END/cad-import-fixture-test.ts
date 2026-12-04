import { test } from "bun:test";
import { strict as assert } from "node:assert";
import { inspectCadMesh } from "./cad-export-geometry.ts";
import { inspectObjWinding, renderedObj } from "./cad-roundtrip-geometry.ts";
import { cadExportScenarioIncludes, cadGeometryScenarioIncludes, cadNegativeScenarioIncludes, cadUsesDefaultStepFixture, tetrahedronStl } from "./cad-import-fixtures.ts";

test("binary STL is a closed tetrahedron independently parsed by Three.js", () => {
  const bytes = tetrahedronStl();
  assert.equal(bytes.length, 284);
  assert.deepEqual(inspectCadMesh("STL", bytes), { triangles: 4, nondegenerate: 4, bounds: [[0, 0, 0], [1000, 1000, 1000]] });
  const data = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const positions: number[] = [];
  for (let face = 0; face < 4; face++) for (let value = 0; value < 9; value++) positions.push(data.getFloat32(84 + face * 50 + 12 + value * 4, true));
  const unique: number[] = [], indices: number[] = [];
  for (let i = 0; i < positions.length; i += 3) {
    const point = positions.slice(i, i + 3);
    let index = -1;
    for (let j = 0; j < unique.length; j += 3) if (point.every((value, axis) => value === unique[j + axis])) { index = j / 3; break; }
    if (index < 0) { index = unique.length / 3; unique.push(...point); }
    indices.push(index);
  }
  assert.deepEqual(inspectObjWinding(renderedObj({ id: "tetra", meshId: "tetra", positions: unique, indices })), { triangles: 4, edges: 6, nonTwoUse: 0, sameDirection: 0 });
});

test("the default and positive I/O journeys include STL without another boot", () => {
  for (const scenario of [undefined, "positive", "stl"]) assert.equal(cadGeometryScenarioIncludes(scenario, "stl"), true);
  for (const scenario of ["obj", "step", "cancel", "unknown"]) assert.equal(cadGeometryScenarioIncludes(scenario, "stl"), false);
});

test("managed I/O selects STEP and STL without repeating OBJ", () => {
  assert.equal(cadGeometryScenarioIncludes("managed", "obj"), false);
  assert.equal(cadGeometryScenarioIncludes("managed", "step"), true);
  assert.equal(cadGeometryScenarioIncludes("managed", "stl"), true);
});

test("managed I/O includes all four negative picker paths", () => {
  for (const kind of ["dwg", "unknown", "oversize", "cancel"] as const) {
    assert.equal(cadNegativeScenarioIncludes("managed", kind), true);
    assert.equal(cadNegativeScenarioIncludes(undefined, kind), true);
    assert.equal(cadNegativeScenarioIncludes(kind, kind), true);
    assert.equal(cadNegativeScenarioIncludes("positive", kind), false);
  }
});

import stepCases from "./cad-step-fixture-selection.json" with {type:"json"};

test("managed STEP always validates its known box even with an inherited override", () => {
  for (const row of stepCases) assert.equal(cadUsesDefaultStepFixture(row.scenario, row.override ?? undefined), row.expectDefault);
});

import exportCases from "./cad-managed-export-cases.json";
import exportSchema from "./cad-managed-export-cases.schema.json";
import Ajv from "ajv";
test("managed exports use the complete same-session format sequence",()=>{
 assert.ok(new Ajv({allowUnionTypes:true}).validate(exportSchema,exportCases));
 for(const row of exportCases)assert.deepEqual(cadExportScenarioIncludes(row.scenario??undefined)?["STEP","OBJ","STL"]:[],row.formats);
});
