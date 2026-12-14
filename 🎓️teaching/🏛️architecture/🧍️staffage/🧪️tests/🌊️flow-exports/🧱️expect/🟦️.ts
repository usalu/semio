/** 🧱️ The few `expect` matchers the flow export checks use, on `node:assert`, so every old assertion stays a plain throwing check inside the subject.
 *
 * @see https://nodejs.org/api/assert.html
 */
import assert from "node:assert/strict";
import { isDeepStrictEqual } from "node:util";

const loose = (value: unknown): unknown => JSON.parse(JSON.stringify(value === undefined ? null : value));
const subset = (actual: any, expected: any): boolean => (expected !== null && typeof expected === "object" && actual !== null && typeof actual === "object" ? Object.keys(expected).every((key) => subset(actual[key], expected[key])) : isDeepStrictEqual(actual, expected));

function matchers(actual: any, label: string | undefined, negate: boolean) {
  const check = (ok: boolean, what: string): void => assert.ok(negate ? !ok : ok, `${label === undefined ? "" : `${label}: `}${negate ? "not " : ""}${what}; got ${JSON.stringify(actual)}`);
  return {
    toBe: (expected: unknown) => check(Object.is(actual, expected), `to be ${JSON.stringify(expected)}`),
    toEqual: (expected: unknown) => check(isDeepStrictEqual(loose(actual), loose(expected)) || (actual instanceof Set && isDeepStrictEqual(actual, expected)), `to equal ${JSON.stringify(expected)}`),
    toMatchObject: (expected: unknown) => check(subset(actual, expected), `to match ${JSON.stringify(expected)}`),
    toBeGreaterThan: (expected: number) => check(actual > expected, `to be greater than ${expected}`),
    toBeGreaterThanOrEqual: (expected: number) => check(actual >= expected, `to be at least ${expected}`),
    toBeLessThan: (expected: number) => check(actual < expected, `to be less than ${expected}`),
    toBeLessThanOrEqual: (expected: number) => check(actual <= expected, `to be at most ${expected}`),
    toBeCloseTo: (expected: number, digits = 2) => check(Math.abs(actual - expected) < 10 ** -digits / 2, `to be close to ${expected}`),
    toBeDefined: () => check(actual !== undefined, "to be defined"),
    toBeUndefined: () => check(actual === undefined, "to be undefined"),
    toContain: (expected: unknown) => check(typeof actual === "string" ? actual.includes(expected as string) : [...actual].includes(expected), `to contain ${JSON.stringify(expected)}`),
    toThrow: (expected?: RegExp) => {
      let message: string | undefined;
      try {
        actual();
      } catch (error) {
        message = (error as Error).message;
      }
      check(message !== undefined && (expected === undefined || expected.test(message)), `to throw ${expected}`);
    },
  };
}

type Hook = () => unknown;
type Group = { before: Hook[]; after: Hook[]; checks: { name: string; run: Hook }[] };
const root: Group = { before: [], after: [], checks: [] };
const groups = new Map<string, Group>();
let current: Group = root;

/** 🧩️ Collects a `describe` group so that one scenario of the adapter runs it, exactly as the old runner did: hooks first, every check in order, hooks last. */
export function describe(name: string, optionsOrBody: unknown, body?: () => void): void {
  const previous = current;
  current = { before: [], after: [], checks: [] };
  groups.set(name, current);
  (typeof optionsOrBody === "function" ? (optionsOrBody as () => void) : body!)();
  current = previous;
}
export const it = (name: string, run: Hook): void => void current.checks.push({ name, run });
export const beforeAll = (run: Hook, _timeoutMs?: number): void => void current.before.push(run);
export const afterAll = (run: Hook, _timeoutMs?: number): void => void current.after.push(run);

/** 🏃️ Runs the root hooks around the hooks and checks of the group whose title starts with `prefix`, and names every check that held. */
export async function runGroup(prefix: string): Promise<string[]> {
  const group = [...groups.entries()].find(([name]) => name.startsWith(prefix))?.[1];
  if (group === undefined) throw new Error(`no group ${prefix}`);
  const held: string[] = [];
  for (const hook of root.before) await hook();
  try {
    for (const hook of group.before) await hook();
    for (const check of group.checks) {
      await check.run();
      held.push(check.name);
    }
    for (const hook of group.after) await hook();
  } finally {
    for (const hook of root.after) await hook();
  }
  return held;
}

/** ✅️ `expect(value, label)` with the matchers above and `.not`. */
export const expect = (actual: unknown, label?: string) => ({ ...matchers(actual, label, false), not: matchers(actual, label, true) });
