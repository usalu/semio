import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const addon = await import(pathToFileURL(resolve(process.argv[2]!)).href);
const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
mkdirSync(generated, { recursive: true });
const cache = mkdtempSync(join(generated, "node-route-"));
try {
  const environment = { ...process.env, SEMIO_RUNTIME_CACHE: cache, SEMIO_RUNTIME_NATIVE_ADDON: "", SEMIO_LANGUAGE: "en" };
  const host = addon.defaultNodeNativePortsV1(environment);
  const owning = host.repo();
  assert.ok(owning, "an executable Repo launcher is required for the managed smoke");
  let calls = 0;
  const ports = {
    ...host,
    compiler: () => { throw new Error("managed execution tried standalone bootstrap"); },
    run: (...request: [string, readonly string[], unknown]) => {
      calls++;
      assert.equal(request[0], owning);
      assert.deepEqual(request[1].slice(0, 4), ["tools", "exec", "rustc", "--"]);
      const result = host.run(...request);
      if (result.status !== 0) process.stderr.write(result.stderr);
      return result;
    },
  };
  const file = addon.ensureNodeNativeAddonV1(ports);
  assert.ok(statSync(file).size > 0);
  assert.equal(addon.ensureNodeNativeAddonV1(ports), file);
  assert.equal(calls, 1);
  process.stdout.write("Managed compiler built a native addon, then reused it without another process.\n");
} finally {
  rmSync(cache, { force: true, recursive: true });
}
