/** 🧰️ Shared harness of the dashboard test adapters: the assertion vocabulary of the migrated suites on node:assert, a registry that runs named proofs in order, and an isolated daemon of a temporary workspace.
 *
 * @see https://nodejs.org/api/assert.html
 * @see ../../🌀️daemon/🧪️tests/🧰️harness/🟦️.ts
 */
import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { readBuildMode } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { installedDashboard } from "../../../📚️library/📦️packages/🟦️typescript/💾️storage/🚀️bootstrap/🎛️dashboard/📦️installation/🟦️.ts";

/** 🚨️ A mismatch the host reports as failed rather than errored. */
export const failure = (message: string): Error => Object.assign(new Error(message), { name: "AssertionError" });

const subset = (actual: any, wanted: any): boolean =>
  typeof wanted === "object" && wanted !== null
    ? typeof actual === "object" && actual !== null && Object.entries(wanted).every(([key, value]) => subset(actual[key], value))
    : Object.is(actual, wanted);

/** ⚖️ The assertion vocabulary of the migrated suites; every matcher throws an `AssertionError` on a mismatch. */
export function expect(value: any, message?: string | Error): any {
  const text = message instanceof Error ? message.message : message;
  const holds = (check: boolean, detail: string) => { if (!check) throw failure(`${text ?? "expectation"}: ${detail}`); };
  const includes = (container: any, part: any) => (typeof container === "string" ? container.includes(part) : container.some((item: any) => { try { deepStrictEqual(item, part); return true; } catch { return false; } }));
  const throws = (part?: string) => { try { value(); } catch (error) { if (part !== undefined) holds(String((error as Error).message).includes(part), `threw ${(error as Error).message}`); return true; } return false; };
  const matchers = (negate: boolean) => ({
    toBe: (expected: any) => { if (negate) holds(!Object.is(value, expected), `${String(value)} is ${String(expected)}`); else strictEqual(value, expected, text); },
    toEqual: (expected: any) => deepStrictEqual(value, expected, text),
    toContain: (part: any) => holds(includes(value, part) !== negate, `${negate ? "contains" : "lacks"} ${String(part)}`),
    toContainEqual: (part: any) => holds(includes(value, part) !== negate, "lacks the equal item"),
    toMatch: (pattern: RegExp) => holds(pattern.test(value) !== negate, `${negate ? "matches" : "misses"} ${String(pattern)}`),
    toMatchObject: (expected: any) => holds(subset(value, expected) !== negate, `${JSON.stringify(value)} does not match ${JSON.stringify(expected)}`),
    toHaveLength: (length: number) => strictEqual(value.length, length, text),
    toBeDefined: () => holds((value !== undefined) !== negate, "definedness differs"),
    toBeUndefined: () => holds((value === undefined) !== negate, "definedness differs"),
    toBeNull: () => holds((value === null) !== negate, `${String(value)} is not null`),
    toBeGreaterThan: (bound: number) => holds((value > bound) !== negate, `${value} is not above ${bound}`),
    toBeLessThan: (bound: number) => holds((value < bound) !== negate, `${value} is not below ${bound}`),
    toThrow: (part?: string) => holds(throws(part) !== negate, negate ? "threw" : "did not throw"),
  });
  const rejects = {
    toThrow: async (part?: string) => { try { await value; } catch (error) { if (part !== undefined) holds(String((error as Error).message).includes(part), `rejected with ${(error as Error).message}`); return; } throw failure(`${text ?? "expectation"}: did not reject`); },
  };
  return { ...matchers(false), not: matchers(true), rejects };
}

/** 🧪️ Named proofs registered by the case and run by the scenarios that own them. */
export function proofs() {
  const registered = new Map<string, () => unknown>();
  return {
    test: (name: string, body: () => unknown, _timeout?: number) => { registered.set(name, body); },
    prove: async (...names: string[]): Promise<{ proved: string[] }> => {
      for (const name of names) {
        const body = registered.get(name);
        if (body === undefined) throw failure(`no proof named ${name}`);
        await body();
      }
      return { proved: names };
    },
  };
}

/** 🧭️ The dashboard binary of this repository, or the one the environment names. */
export function binary(): string {
  const repo = resolve(import.meta.dir, "../../../../../../..");
  return process.env.SEMIO_DASHBOARD_BIN ?? installedDashboard(repo, readBuildMode(process.env.SEMIO_BUILD_MODE), repo);
}

export type Semio = { code: number; out: string; err: string; lines: string[] };
export type Daemon = { root: string; semio: (args: string[]) => Semio; stop: () => Promise<void> };

/** 🌀️ A daemon of a temporary workspace under its own instance name, so the developer's daemon stays untouched. */
export async function isolatedDaemon(label: string, tools: unknown[], extra: Record<string, string> = {}): Promise<Daemon> {
  const environment = { ...process.env, SEMIO_DASHBOARD_INSTANCE: `${label}-${process.pid}-${Date.now()}`, SEMIO_LANGUAGE: "en", ...extra } as Record<string, string>;
  const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), `semio-${label}-`));
  mkdirSync(root, { recursive: true });
  writeFileSync(join(root, "package.json"), JSON.stringify({ name: "journey" }));
  writeFileSync(join(root, "📋️project.json"), JSON.stringify({ name: "w", targets: {}, metadata: { semio: { dashboard: { tools } } } }));
  const semio = (args: string[]): Semio => {
    const run = Bun.spawnSync([binary(), ...args, "--root", root], { cwd: root, env: environment, stdout: "pipe", stderr: "pipe" });
    const out = run.stdout.toString();
    return { code: run.exitCode, out, err: run.stderr.toString(), lines: out.split(/\r?\n/u).filter((line) => line !== "") };
  };
  const daemon = Bun.spawn([binary(), "daemon", "serve", "--root", root], { cwd: root, env: environment, stdout: "ignore", stderr: "ignore" });
  const stop = async () => {
    semio(["daemon", "stop"]);
    await Promise.race([daemon.exited, Bun.sleep(5000)]);
    daemon.kill();
    await Bun.sleep(300);
    rmSync(root, { recursive: true, force: true, maxRetries: 30, retryDelay: 200 });
  };
  for (let attempt = 0; attempt < 100; attempt++) {
    if (semio(["daemon", "status"]).out.includes("daemon pid")) return { root, semio, stop };
    await Bun.sleep(100);
  }
  await stop();
  throw failure("the isolated daemon did not come up");
}
