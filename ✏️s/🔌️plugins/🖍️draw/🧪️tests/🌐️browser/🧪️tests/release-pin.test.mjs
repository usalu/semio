import { test } from "node:test";
import assert from "node:assert/strict";
import { validateReleasePinV1 } from "../🔒️release-pin.mjs";

const version = "a".repeat(64), other = "b".repeat(64);
const pin = { version, entry: "assets/entry-A.js" };
const accepted = { ...pin, schema: "semio.release/v1", kind: "release" };

test("browser acceptance binds the pages response to the staged release identity", () => {
  assert.deepEqual(validateReleasePinV1(accepted, { version }), pin);
  assert.deepEqual(validateReleasePinV1(accepted, pin), pin);
  assert.throws(() => validateReleasePinV1({ ...accepted, kind: "preview" }, pin), /production release/u);
  assert.throws(() => validateReleasePinV1({ ...accepted, version: other }, pin), /version changed/u);
  assert.throws(() => validateReleasePinV1({ ...accepted, entry: "assets/entry-B.js" }, pin), /entry changed/u);
  for (const entry of ["", "../index.js", "assets//entry.js", "assets/../entry.js", "https://example.test/entry.js"]) {
    assert.throws(() => validateReleasePinV1({ ...accepted, entry }, pin), /invalid entry/u);
  }
  assert.throws(() => validateReleasePinV1(accepted, { version: "latest" }), /version pin/u);
});
