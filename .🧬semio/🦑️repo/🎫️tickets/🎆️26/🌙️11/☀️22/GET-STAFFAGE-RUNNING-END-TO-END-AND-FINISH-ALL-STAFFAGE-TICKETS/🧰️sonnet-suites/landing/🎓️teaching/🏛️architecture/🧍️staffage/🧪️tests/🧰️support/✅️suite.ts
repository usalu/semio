/** ✅️ The legacy checks of a staffage case, kept verbatim and grouped by scenario: `describe`, `it`, `it.each` and `expect` collect and run outside a test runner, so an adapter subject can run every assertion of the group of its scenario and throw on the first breach list.
 *
 * @see https://vitest.dev/api/expect.html
 */
import * as chai from "chai";
import { JestAsymmetricMatchers, JestChaiExpect, JestExtend } from "@vitest/expect";

chai.use(JestExtend);
chai.use(JestChaiExpect);
chai.use(JestAsymmetricMatchers);

/** 🧪️ The matcher entry point of the checks. */
export const expect: any = Object.assign((value: unknown, message?: string) => chai.expect(value, message) as any, chai.expect, {
  unreachable: (message?: string): never => {
    throw new Error(message ?? "expected not to be reached");
  },
});
for (const name of ["any", "anything", "objectContaining", "arrayContaining", "stringContaining", "stringMatching", "closeTo"]) (expect as any)[name] = (chai.expect as any)[name];

type Body = (...args: unknown[]) => unknown;
type Entry = { readonly title: string; readonly body: Body };

/** 🗂️ One collection of checks. */
export function suite() {
  const groups = new Map<string, Entry[]>();
  const setups: Body[] = [];
  let current = "";
  let prepared: Promise<void> | undefined;
  const push = (title: string, body: Body): void => {
    if (!groups.has(current)) groups.set(current, []);
    groups.get(current)!.push({ title, body });
  };
  const bodyOf = (first: unknown, second: unknown): Body => (typeof first === "function" ? first : second) as Body;
  const format = (title: string, row: unknown): string => title.replace(/%[isd]/u, String(row));
  function each<T>(rows: readonly T[]) {
    function run(title: string, body: (row: T) => unknown): void;
    function run(title: string, options: unknown, body: (row: T) => unknown): void;
    function run(title: string, first: unknown, second?: unknown): void {
      const body = bodyOf(first, second);
      for (const row of rows) push(format(title, row), () => body(row));
    }
    return run;
  }
  const it = Object.assign((title: string, first: unknown, second?: unknown) => push(title, bodyOf(first, second)), { each });
  return {
    it,
    group: (name: string): void => {
      current = name;
    },
    describe: (_name: string, body: () => void): void => body(),
    beforeAll: (body: Body): void => {
      setups.push(body);
    },
    run: async (name: string): Promise<{ readonly checks: number }> => {
      prepared ??= (async () => {
        for (const setup of setups) await setup();
      })();
      await prepared;
      const entries = groups.get(name) ?? [];
      if (entries.length === 0) throw new Error(`no checks collected for the group "${name}"`);
      const failures: string[] = [];
      for (const { title, body } of entries) {
        try {
          await body();
        } catch (error) {
          failures.push(`${title}: ${(error as Error).message}`);
        }
      }
      if (failures.length > 0) throw new Error(`${failures.length} of ${entries.length} checks of "${name}" failed\n${failures.join("\n")}`);
      return { checks: entries.length };
    },
  };
}
