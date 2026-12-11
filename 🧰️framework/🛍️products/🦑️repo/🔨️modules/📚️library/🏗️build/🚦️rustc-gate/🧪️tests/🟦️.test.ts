import {expect, test} from "bun:test";
import {chmodSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname, join, resolve} from "node:path";
import {spawnSync} from "node:child_process";
import {ensureRustcGate, sourceDigest} from "../🚀️ensure/🟦️.ts";

const module = resolve(import.meta.dir, "..");
const entry = join(module, "📌️entry");
const unix = process.platform !== "win32" || spawnSync("sh", ["-c", "true"]).status === 0;

test("the tracked Windows entry is built from the current source", () => {
  expect(readFileSync(join(entry, "rustc-gate.exe.source-sha256"), "utf8")).toBe(sourceDigest());
  expect(statSync(join(entry, "rustc-gate.exe")).size).toBeGreaterThan(100_000);
});

test.skipIf(process.platform !== "win32")("the tracked Windows entry passes a probe through to the real compiler without any pool", () => {
  const run = spawnSync(join(entry, "rustc-gate.exe"), ["--version"], {env: {...process.env, SEMIO_RUSTC_GATE_REAL: process.execPath, SEMIO_RUSTC_GATE_DIR: join(tmpdir(), "no-such-pool-" + process.pid)}, encoding: "utf8"});
  expect(run.status).toBe(0);
  expect(run.stdout.trim()).toMatch(/^\d+\.\d+\.\d+/);
});

function tree(withGate: boolean): {script: string; real: string; root: string} {
  const root = mkdtempSync(join(tmpdir(), "gate-entry-"));
  const directory = join(root, "🧰️framework", "gate", "📌️entry");
  mkdirSync(directory, {recursive: true});
  const script = join(directory, "rustc-gate");
  copyFileSync(join(entry, "rustc-gate"), script);
  chmodSync(script, 0o755);
  const real = join(root, "real-rustc");
  writeFileSync(real, '#!/bin/sh\necho "real:$*"\n');
  chmodSync(real, 0o755);
  if (withGate) {
    mkdirSync(join(root, ".cache", "rustc-gate"), {recursive: true});
    const gate = join(root, ".cache", "rustc-gate", "rustc-gate");
    writeFileSync(gate, '#!/bin/sh\necho "gate:$*"\n');
    chmodSync(gate, 0o755);
  }
  return {script, real, root};
}

test.skipIf(!unix)("the Unix entry fails open: no gate binary compiles with the real rustc and a warning, a probe stays quiet", () => {
  const {script, real, root} = tree(false);
  const env = {...process.env, SEMIO_RUSTC_GATE_REAL: real};
  const compile = spawnSync("sh", [script, "--crate-name", "x", "a.rs"], {env, encoding: "utf8"});
  expect(compile.status).toBe(0);
  expect(compile.stdout.trim()).toBe("real:--crate-name x a.rs");
  expect(compile.stderr).toContain("compiling unadmitted");
  const probe = spawnSync("sh", [script, "-vV"], {env, encoding: "utf8"});
  expect(probe.stdout.trim()).toBe("real:-vV");
  expect(probe.stderr).toBe("");
  rmSync(root, {recursive: true, force: true});
});

test.skipIf(!unix)("the Unix entry hands over to the per-machine gate when it is built", () => {
  const {script, real, root} = tree(true);
  const run = spawnSync("sh", [script, "--crate-name", "x"], {env: {...process.env, SEMIO_RUSTC_GATE_REAL: real}, encoding: "utf8"});
  expect(run.stdout.trim()).toBe("gate:--crate-name x");
  expect(run.stderr).toBe("");
  rmSync(root, {recursive: true, force: true});
});

test("ensure builds the per-machine gate once, is idempotent and fixes the entry mode", () => {
  const root = mkdtempSync(join(tmpdir(), "gate-ensure-"));
  mkdirSync(join(root, ".cargo"));
  writeFileSync(join(root, ".cargo", "config.toml"), "");
  const first = ensureRustcGate(root);
  expect(existsSync(first)).toBe(true);
  const stamp = statSync(first).mtimeMs;
  expect(ensureRustcGate(root)).toBe(first);
  expect(statSync(first).mtimeMs).toBe(stamp);
  if (process.platform !== "win32") expect(statSync(join(entry, "rustc-gate")).mode & 0o111).not.toBe(0);
  rmSync(root, {recursive: true, force: true});
});
