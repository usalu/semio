/** 🧩️ Lets `bun:test` suites run under node where bun is absent. */
import { register } from "node:module";

const shim = `import { describe, it, test } from "node:test";
import assert from "node:assert/strict";
export { describe, it, test };
export const expect = (actual) => {
  const check = (negated) => new Proxy({
    toBe: (e) => Object.is(actual, e), toEqual: (e) => { try { assert.deepStrictEqual(actual, e); return true; } catch { return false; } },
    toBeLessThan: (e) => actual < e, toBeGreaterThan: (e) => actual > e, toContain: (e) => actual.includes(e),
  }, { get: (rows, name) => name === "not" ? check(true) : (e) => assert.ok(rows[name](e) !== negated, name + " " + JSON.stringify(actual)?.slice(0, 300) + " / " + JSON.stringify(e)?.slice(0, 300)) });
  return check(false);
};`;
register(`data:text/javascript,${encodeURIComponent(`export async function resolve(s, c, n) { return s === "bun:test" ? { url: "data:text/javascript,${encodeURIComponent(shim)}", shortCircuit: true } : n(s, c); }`)}`);
