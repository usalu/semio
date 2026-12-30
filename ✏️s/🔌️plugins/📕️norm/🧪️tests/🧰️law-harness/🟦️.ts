/** 🧰️ Lets a norm law written as `test`/`expect` run as a conformance scenario handler of the test host: laws register at import, a scenario runs the ones it names and projects their names, and `bun test <suite>` executes every one of them (`-t <norm>` selects one). */
import assert from "node:assert/strict";
import * as runner from "bun:test";
import { isDeepStrictEqual } from "node:util";

type Law = { name: string; run: () => void | Promise<void> };
const laws: Law[] = [];
const scope: string[] = [];

/** 🗂️ Groups laws under a name prefix. */
export function describe(name: string, body: () => void): void {
  scope.push(name);
  body();
  scope.pop();
}

/** 🧪️ Hands a law to the bun runner when this process is one; under the test host and `bun run` the runner refuses and the law stays registered only. */
function enlist(law: Law, timeoutMs?: number): void {
  try {
    runner.test(law.name, law.run, timeoutMs);
  } catch (error) {
    if (!String(error).includes("outside of the test runner")) throw error;
  }
}

/** 📜️ Registers one law; the timeout applies under the bun runner. */
export function test(name: string, run: () => void | Promise<void>, timeoutMs?: number): void {
  const law = { name: [...scope, name].join(" "), run };
  laws.push(law);
  enlist(law, timeoutMs);
}

/** 🚪️ Registers a law only when `entry` is the file `bun test` was asked to run, for a module that other suites or commands also import. */
export function entryLaw(entry: string, name: string, run: () => void | Promise<void>, timeoutMs?: number): void {
  if (Bun.main === entry) test(name, run, timeoutMs);
}

/** 🚧️ Fails a direct `bun test` of an entry that only a command can run, instead of the runner's silent zero-test pass. */
export function commandOnly(entry: string, command: string): void {
  entryLaw(entry, `runs through ${command}`, () => assert.fail(`nothing was tested, run: ${command} / nichts wurde geprüft, ausführen: ${command}`));
}

type Matchers = {
  toBe(expected: unknown): void;
  toEqual(expected: unknown): void;
  toBeDefined(): void;
  toContain(item: unknown): void;
  toBeGreaterThan(bound: number): void;
  toBeLessThan(bound: number): void;
  toBeCloseTo(expected: number, digits?: number): void;
  toThrow(): void;
};

function matchers(actual: unknown, message: string | undefined, negate: boolean): Matchers {
  const check = (holds: boolean, text: string): void => assert.ok(holds !== negate, message === undefined ? `${negate ? "not " : ""}${text}` : `${message}: ${negate ? "not " : ""}${text}`);
  const show = (value: unknown): string => JSON.stringify(value)?.slice(0, 400) ?? String(value);
  return {
    toBe: (expected) => check(Object.is(actual, expected), `expected ${show(actual)} to be ${show(expected)}`),
    toEqual: (expected) => check(isDeepStrictEqual(actual, expected), `expected ${show(actual)} to equal ${show(expected)}`),
    toBeDefined: () => check(actual !== undefined, `expected a defined value`),
    toContain: (item) => check(Array.isArray(actual) ? actual.some((entry) => isDeepStrictEqual(entry, item)) : String(actual).includes(String(item)), `expected ${show(actual)} to contain ${show(item)}`),
    toBeGreaterThan: (bound) => check((actual as number) > bound, `expected ${show(actual)} to exceed ${bound}`),
    toBeLessThan: (bound) => check((actual as number) < bound, `expected ${show(actual)} to be below ${bound}`),
    toBeCloseTo: (expected, digits = 2) => check(Math.abs((actual as number) - expected) < 10 ** -digits / 2, `expected ${show(actual)} to be close to ${expected}`),
    toThrow: () => {
      let threw = false;
      try {
        (actual as () => unknown)();
      } catch {
        threw = true;
      }
      check(threw, "expected the call to throw");
    },
  };
}

/** 🎯️ The assertion entry of a law. */
export function expect(actual: unknown, message?: string): Matchers & { not: Matchers } {
  return { ...matchers(actual, message, false), not: matchers(actual, message, true) };
}

/** 🏃️ Runs the registered laws whose name starts with one of `prefixes` (all when none), fails on the first violation and projects the names that held; a prefix matching no law is an error. */
export async function runLaws(prefixes: readonly string[] = []): Promise<{ projection: { laws: string[] } }> {
  const missing = prefixes.filter((prefix) => !laws.some((law) => law.name.startsWith(prefix)));
  assert.ok(missing.length === 0, `no law starts with ${missing.join(", ")}`);
  const chosen = laws.filter((law) => prefixes.length === 0 || prefixes.some((prefix) => law.name.startsWith(prefix)));
  for (const law of chosen) await law.run();
  return { projection: { laws: chosen.map((law) => law.name) } };
}
