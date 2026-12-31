import { afterEach, expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import fixture from "./raster-frontend-source-parity.json";

const generated = fileURLToPath(new URL("../🗑️generated/", import.meta.url));
const script = fileURLToPath(new URL("./source-parity.ts", import.meta.url));
const dirs: string[] = [];
afterEach(() => {
  for (const dir of dirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

const write = (base: string, path: string, bytes: string) => {
  const resolved = join(base, path);
  mkdirSync(dirname(resolved), { recursive: true });
  writeFileSync(resolved, bytes);
};

test("the release digest watches executable inputs, browser assets and dependency selectors", () => {
  mkdirSync(generated, { recursive: true });
  const dir = mkdtempSync(join(generated, "parity-"));
  dirs.push(dir);
  const live = join(dir, "live"), snapshot = join(dir, "snapshot");
  const record = join(dir, "rows.json");
  for (const [index, path] of [...fixture.included, ...fixture.excluded].entries()) {
    for (const base of [live, snapshot]) write(base, path, `source-${index}`);
  }
  const run = (...args: string[]) => Bun.spawnSync([process.execPath, script, ...args], { cwd: live });
  const captured = run(snapshot, `--record=${record}`);
  expect(captured.exitCode).toBe(0);
  const rows = new Map<string, string>(JSON.parse(readFileSync(record, "utf8")));
  expect([...rows.keys()].sort()).toEqual([...fixture.included].sort());
  expect(run("-", `--check=${record}`).exitCode).toBe(0);
  for (const path of fixture.excluded) write(live, path, "ignored change");
  expect(run("-", `--check=${record}`).exitCode).toBe(0);
  for (const path of fixture.included) {
    const original = readFileSync(join(live, path), "utf8");
    write(live, path, original + "x");
    const result = run("-", `--check=${record}`);
    expect(result.exitCode).toBe(1);
    expect(result.stdout.toString()).toContain(path);
    write(live, path, original);
  }
  expect(run("-", `--check=${record}`).exitCode).toBe(0);
});
