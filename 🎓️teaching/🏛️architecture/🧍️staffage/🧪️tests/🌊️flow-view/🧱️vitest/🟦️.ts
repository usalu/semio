/** 🧱️ The checks of this case keep their original assertions: a minimal registry for `describe`, `it` and `expect` that runs them inside the scenarios of the adapter and throws the first failed one.
 *
 * @see https://nodejs.org/api/assert.html
 */
import assert from "node:assert/strict";

type Check = () => unknown;
const registry = new Map<string, Check>();
const path: string[] = [];

export function describe(name: string, body: () => void): void {
  path.push(name);
  try {
    body();
  } finally {
    path.pop();
  }
}

const format = (title: string, row: unknown): string => {
  const values = Array.isArray(row) ? row : [row];
  let index = 0;
  return title.replace(/%[sdif]/gu, () => String(values[index++]));
};

type Row<T> = [T] extends [readonly unknown[]] ? T : readonly [T];

function each<T>(rows: readonly T[]) {
  function run(name: string, body: (...row: Row<T>) => unknown): void;
  function run(name: string, options: unknown, body: (...row: Row<T>) => unknown): void;
  function run(name: string, ...rest: unknown[]): void {
    const body = rest.find((value) => typeof value === "function") as (...row: unknown[]) => unknown;
    for (const row of rows) registry.set([...path, format(name, row)].join(" > "), () => body(...(Array.isArray(row) ? row : [row])));
  }
  return run;
}

export const it = Object.assign(
  (name: string, ...rest: unknown[]): void => {
    registry.set([...path, name].join(" > "), rest.find((value) => typeof value === "function") as Check);
  },
  { each },
);

export const names = (): string[] => [...registry.keys()];

export async function run(...picked: string[]): Promise<number> {
  for (const name of picked) {
    const check = registry.get(name);
    if (check === undefined) throw new Error(`no check named ${name}`);
    await check();
  }
  return picked.length;
}

export async function runMatching(pattern: RegExp): Promise<number> {
  const picked = names().filter((name) => pattern.test(name));
  if (picked.length === 0) throw new Error(`no check matches ${pattern}`);
  return run(...picked);
}

const subset = (actual: any, expected: any): boolean => {
  if (expected === null || typeof expected !== "object") return Object.is(actual, expected);
  if (actual === null || typeof actual !== "object") return false;
  return Object.keys(expected).every((key) => subset(actual[key], expected[key]));
};
const plain = (value: any): any => (Array.isArray(value) ? value.map(plain) : value !== null && typeof value === "object" && Object.getPrototypeOf(value) === Object.prototype ? Object.fromEntries(Object.entries(value).filter(([, v]) => v !== undefined).map(([k, v]) => [k, plain(v)])) : value);

function matchers(actual: any, message: string | undefined, negate: boolean) {
  const check = (ok: boolean, what: string): void => assert.ok(negate ? !ok : ok, `${message ?? "expect"}: ${negate ? "not " : ""}${what} (actual ${typeof actual === "object" ? JSON.stringify(actual)?.slice(0, 300) : String(actual)})`);
  return {
    toBe: (expected: unknown) => check(Object.is(actual, expected), `toBe ${String(expected)}`),
    toEqual: (expected: unknown) => {
      let ok = true;
      try {
        assert.deepStrictEqual(plain(actual), plain(expected));
      } catch {
        ok = false;
      }
      check(ok, `toEqual ${JSON.stringify(expected)?.slice(0, 300)}`);
    },
    toBeGreaterThan: (expected: number) => check(actual > expected, `> ${expected}`),
    toBeGreaterThanOrEqual: (expected: number) => check(actual >= expected, `>= ${expected}`),
    toBeLessThan: (expected: number) => check(actual < expected, `< ${expected}`),
    toBeLessThanOrEqual: (expected: number) => check(actual <= expected, `<= ${expected}`),
    toBeCloseTo: (expected: number, digits = 2) => check(Math.abs(actual - expected) < 10 ** -digits / 2, `close to ${expected} (${digits} digits)`),
    toBeNull: () => check(actual === null, "null"),
    toBeDefined: () => check(actual !== undefined, "defined"),
    toBeUndefined: () => check(actual === undefined, "undefined"),
    toBeTruthy: () => check(Boolean(actual), "truthy"),
    toBeFalsy: () => check(!actual, "falsy"),
    toBeInstanceOf: (type: new (...args: any[]) => unknown) => check(actual instanceof type, `instance of ${type.name}`),
    toMatch: (expected: RegExp | string) => check(typeof expected === "string" ? String(actual).includes(expected) : expected.test(String(actual)), `match ${String(expected)}`),
    toContain: (expected: unknown) => check(typeof actual === "string" ? actual.includes(String(expected)) : [...actual].includes(expected), `contain ${String(expected)}`),
    toHaveLength: (expected: number) => check(actual.length === expected, `length ${expected}`),
    toMatchObject: (expected: unknown) => check(subset(actual, expected), `match object ${JSON.stringify(expected)?.slice(0, 300)}`),
    toThrow: (expected?: RegExp | string) => {
      let error: unknown;
      try {
        actual();
      } catch (caught) {
        error = caught;
      }
      check(error !== undefined && (expected === undefined || (typeof expected === "string" ? String((error as Error).message).includes(expected) : expected.test(String((error as Error).message)))), "throw");
    },
  };
}

export function expect(actual: unknown, message?: string) {
  return {
    ...matchers(actual, message, false),
    not: matchers(actual, message, true),
    rejects: {
      toThrow: async (expected?: RegExp | string) => {
        let error: unknown;
        try {
          await (typeof actual === "function" ? (actual as () => unknown)() : actual);
        } catch (caught) {
          error = caught;
        }
        assert.ok(error !== undefined && (expected === undefined || (typeof expected === "string" ? String((error as Error).message).includes(expected) : expected.test(String((error as Error).message)))), `${message ?? "expect"}: rejects.toThrow`);
      },
      toBeInstanceOf: async (type: new (...args: any[]) => unknown) => {
        let error: unknown;
        try {
          await (typeof actual === "function" ? (actual as () => unknown)() : actual);
        } catch (caught) {
          error = caught;
        }
        assert.ok(error instanceof type, `${message ?? "expect"}: rejects instance of ${type.name}`);
      },
    },
  };
}
