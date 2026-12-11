import assert from "node:assert/strict";
import {isAbsolute,resolve} from "node:path";
export function publicationPath(value) {
  assert.ok(typeof value === "string" && isAbsolute(value), "absolute WGPU renderer publication required");
  return resolve(value);
}
