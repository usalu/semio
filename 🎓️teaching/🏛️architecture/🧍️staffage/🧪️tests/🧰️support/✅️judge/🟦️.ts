/** ✅️ Runs the named checks of a scenario one after another and reports which of them ran and which failed: the oracle role of a model case judges with the third-party references, the subject role states the names it claims.
 *
 * @see https://vitest.dev/api/expect.html
 */

/** 🧾️ A named check: it throws when the contract is broken. */
export type Check = readonly [name: string, run: () => unknown | Promise<unknown>];

/** 📋️ The verdict of a run: every name that ran in order and one line per failed check. */
export type Verdict = { readonly ran: readonly string[]; readonly failures: readonly string[] };

/** 🏷️ The names of the checks, as the subject claims them. */
export const claimed = (checks: readonly Check[]): Verdict => ({ ran: checks.map(([name]) => name), failures: [] });

/** ⚖️ Runs every check, collecting the first line of the message of each failure. */
export async function judge(checks: readonly Check[]): Promise<Verdict> {
  const ran: string[] = [];
  const failures: string[] = [];
  for (const [name, run] of checks) {
    ran.push(name);
    try {
      await run();
    } catch (error) {
      failures.push(`${name}: ${(error instanceof Error ? error.message : String(error)).split("\n").slice(0, 3).join(" | ")}`);
    }
  }
  return { ran, failures };
}

type Body = () => unknown | Promise<unknown>;
type Row<T> = [T] extends [readonly unknown[]] ? T : readonly [T];
type Each = <T>(rows: readonly T[]) => {
  (name: string, body: (...row: Row<T>) => unknown): void;
  (name: string, options: unknown, body: (...row: Row<T>) => unknown): void;
};

/** 📚️ The vitest-shaped `describe` and `it` of a legacy file collected lazily: `checksOf(group)` runs the body of the describe once and returns its tests as named checks, so a scenario judges exactly the tests it owns. */
export function collector(): { readonly describe: (name: string, body: () => void) => void; readonly it: ((name: string, ...rest: unknown[]) => void) & { each: Each }; readonly checksOf: (group: string, pattern?: RegExp) => Check[] } {
  const bodies = new Map<string, () => void>();
  const memo = new Map<string, Check[]>();
  let sink: Check[] = [];
  const named = (template: string, row: unknown): string => {
    const values = Array.isArray(row) ? row : [row];
    let index = 0;
    const filled = template.replace(/%[sid]/gu, () => String(values[index++]));
    return filled.replace(/\$([a-zA-Z_]+)/gu, (_, key: string) => String((row as Record<string, unknown>)?.[key]));
  };
  const last = (rest: unknown[]): Body => rest[rest.length - 1] as Body;
  const it = Object.assign((name: string, ...rest: unknown[]): void => void sink.push([name, last(rest)]), {
    each: ((rows: readonly unknown[]) => (name: string, ...rest: unknown[]): void => void rows.forEach((row) => sink.push([named(name, row), () => (last(rest) as (...args: unknown[]) => unknown)(...(Array.isArray(row) ? row : [row]))]))) as Each,
  });
  return {
    describe: (name, body) => void bodies.set(name, body),
    it,
    checksOf: (group, pattern) => {
      const cached = memo.get(group);
      if (cached !== undefined) return pattern === undefined ? cached : cached.filter(([name]) => pattern.test(name));
      const collected: Check[] = [];
      memo.set(group, collected);
      const previous = sink;
      sink = collected;
      try {
        const body = bodies.get(group);
        if (body === undefined) throw new Error(`no describe named ${group}`);
        body();
      } finally {
        sink = previous;
      }
      return pattern === undefined ? collected : collected.filter(([name]) => pattern.test(name));
    },
  };
}
