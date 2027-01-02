import assert from "node:assert/strict";
import spec from "./bim-ifc-storey-spec.ts";

function record(value: unknown): Record<string, unknown> {
  assert.ok(value && typeof value === "object" && !Array.isArray(value), "Expected native model object");
  return value as Record<string, unknown>;
}

/** 📐 Checks the two-storey stack and its building-local upper column. */
export function verifyIfcStoreyModelV1(value: unknown) {
  const model = record(value);
  const storeys = record(model.storeys);
  assert.deepEqual(Object.keys(storeys).sort(), [spec.groundId, spec.upperId]);
  const ground = record(storeys[spec.groundId]);
  const upper = record(storeys[spec.upperId]);
  const columns = record(model.columns);
  assert.deepEqual(Object.keys(columns).sort(), [spec.groundColumnId, spec.upperColumnId]);
  assert.equal(record(columns[spec.groundColumnId]).storey, spec.groundId);
  const column = record(columns[spec.upperColumnId]);
  const position = record(column.position);
  assert.equal(column.storey, spec.upperId);
  return checkIfcStoreyMeasurementsV1({
    groundLevel: ground.level,
    upperLevel: upper.level,
    groundHeight: ground.height,
    columnX: position.x,
    columnY: position.y,
    columnBaseOffset: column.base_offset,
    columnHeight: record(record(column.top).Unconnected).height,
  });
}

/** 📏 Validates persisted measurements in metres without accepting unit coercion. */
export function checkIfcStoreyMeasurementsV1(value: unknown): typeof spec.measurements {
  const measured = record(value);
  assert.deepEqual(Object.keys(measured).sort(), Object.keys(spec.measurements).sort());
  assert.equal(measured.groundLevel, spec.measurements.groundLevel);
  assert.equal(measured.upperLevel, spec.measurements.upperLevel);
  for (const [name, expected] of Object.entries(spec.measurements)) {
    const actual = measured[name];
    assert.ok(typeof actual === "number" && Number.isFinite(actual) && Math.abs(actual - expected) <= spec.tolerance, "Unexpected IFC Storey measurement " + name);
  }
  return measured as typeof spec.measurements;
}
