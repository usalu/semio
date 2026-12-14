/** 🧪️ Law: the `wasm` route installs nothing and starts no cargo when the recorded module is the build of exactly these sources (a fake `repo` that fails proves it), and it does call `repo cargo` when the digest differs or the recorded configuration does not serve the wanted one.
 * @see ../📜️script.ts the route, ../🔏️digest/🟦️.ts the digest */
import { expect, test } from "bun:test";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { digestPath, serves, sourceDigest } from "../🔏️digest/🟦️.ts";

const crate = join(import.meta.dirname, "..");
const wasm = join(crate, "../..", "staffage_dwg.wasm");

function run(configuration: string): { status: number | null; stdout: string; calls: string } {
  const bin = mkdtempSync(join(tmpdir(), "dwg-script-"));
  const log = join(bin, "calls.txt");
  mkdirSync(bin, { recursive: true });
  writeFileSync(join(bin, "repo"), `#!/bin/sh\necho "$@" >> ${log}\nexit 99\n`);
  chmodSync(join(bin, "repo"), 0o755);
  const result = spawnSync(process.execPath, [join(crate, "📜️script.ts"), "wasm"], { encoding: "utf8", env: { ...process.env, PATH: `${bin}:${process.env.PATH}`, SEMIO_BUILD_MODE: configuration } });
  let calls = "";
  try { calls = readFileSync(log, "utf8"); } catch { calls = ""; }
  return { status: result.status, stdout: result.stdout, calls };
}

test("a module recorded for exactly these sources needs no cargo", () => {
  const recorded = readFileSync(digestPath(wasm), "utf8").trim();
  expect(recorded).toBe(sourceDigest(crate));
  const configuration = (() => { try { return readFileSync(`${wasm}.configuration`, "utf8").trim(); } catch { return "release"; } })();
  const result = run(configuration);
  expect(result.calls).toBe("");
  expect(result.status).toBe(0);
  expect(result.stdout.trim()).toBe(wasm);
});

test("a release module serves both configurations, a prototype module only its own", () => {
  expect([serves("release", "release"), serves("release", "prototype"), serves("prototype", "prototype"), serves(undefined, "release")]).toEqual([true, true, true, true]);
  expect(serves("prototype", "release")).toBe(false);
  const recorded = existsSync(`${wasm}.configuration`) ? readFileSync(`${wasm}.configuration`, "utf8").trim() : undefined;
  for (const wanted of ["prototype", "release"] as const) {
    const result = run(wanted);
    expect(result.calls.includes("cargo")).toBe(!serves(recorded, wanted));
    expect(result.status === 0).toBe(serves(recorded, wanted));
  }
});
