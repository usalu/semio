import nt from "node:test";
import assert from "node:assert/strict";
export const test = nt;
export function expect(actual) {
  return {
    toBe: (e) => assert.equal(actual, e),
    toEqual: (e) => assert.deepStrictEqual(actual, e),
    rejects: { toThrow: (m) => assert.rejects(actual, { message: m }) },
  };
}
