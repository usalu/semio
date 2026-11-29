import { expect, test } from "bun:test";
import assert from "node:assert/strict";
import { Vector3 } from "three";
import { decodePackValue } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation/🧪️tests/🧫️fixtures/🔁️math.json";

test("recorded completed Math reply agrees with Three.js", () => {
  const input = JSON.parse(fixture.request.inputJson);
  const expected = new Vector3(input.x?.value ?? 0, input.y?.value ?? 0, input.z.value);
  const reply = decodePackValue(Buffer.from(fixture.completion.wireHex, "hex"));
  assert(reply && typeof reply === "object" && "done" in reply && "phase" in reply && "output" in reply);
  expect(reply.done).toBe(true);
  expect(reply.phase).toBe("complete");
  const units = { kind: "uint", value: BigInt(fixture.completion.units) };
  expect(reply.unitsDone).toEqual(units);
  expect(reply.unitsTotal).toEqual(units);
  const output = reply.output;
  assert(output && typeof output === "object" && "vectorOut" in output);
  const vector = output.vectorOut;
  assert(vector && typeof vector === "object" && "x" in vector && "y" in vector && "z" in vector);
  const { x, y, z } = vector;
  assert(typeof x === "number" && typeof y === "number" && typeof z === "number");
  expect(new Vector3(x, y, z).equals(expected)).toBe(true);
});
