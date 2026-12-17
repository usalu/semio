import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const addon = await import(pathToFileURL(resolve(process.argv[2]!)).href);
const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
mkdirSync(generated, { recursive: true });
const cache = mkdtempSync(join(generated, "node-guard-"));
try {
  const liveLauncher = addon.defaultNodeNativePortsV1().repo();
  const name = process.platform === "win32" ? "repo.exe" : "repo";
  const bin = join(cache, "bin");
  mkdirSync(bin);
  const candidate = join(bin, name);
  const environment = { ...process.env, PATH: bin, Path: bin, SEMIO_TOOL_REPO: "", SEMIO_REPO_BINARY: "", SEMIO_RUNTIME_CACHE: cache, SEMIO_RUNTIME_NATIVE_ADDON: "", SEMIO_LANGUAGE: "en" };
  const host = addon.defaultNodeNativePortsV1(environment);
  assert.equal(host.repo(), undefined);
  const cases = [() => mkdirSync(candidate), ...(process.platform === "win32" ? [] : [
    () => writeFileSync(candidate, "non-executable", { mode: 0o644 }),
    () => symlinkSync(join(bin, "missing"), candidate),
  ])];
  for (const create of cases) {
    create();
    assert.equal(host.repo(), candidate);
    let attempts = 0;
    assert.throws(() => addon.ensureNodeNativeAddonV1({
      ...host,
      repo: () => { const selected = host.repo(); rmSync(candidate, { recursive: true, force: true }); return selected; },
      compiler: () => { throw new Error("raw bootstrap escaped"); },
      run: (program: string, args: readonly string[], options: unknown) => {
        attempts++;
        assert.equal(program, candidate);
        assert.deepEqual(args.slice(0, 4), ["tools", "exec", "rustc", "--"]);
        return host.run(program, args, options);
      },
    }), /compiler status null/u);
    assert.equal(attempts, 1);
    assert.equal(host.repo(), undefined);
  }
  if (process.platform !== "win32" && liveLauncher !== undefined) {
    symlinkSync(liveLauncher, candidate);
    assert.equal(host.repo(), candidate);
  }
  console.log(`${cases.length} present launcher kinds failed closed even when removed before spawn.`);
} finally {
  rmSync(cache, { force: true, recursive: true });
}
