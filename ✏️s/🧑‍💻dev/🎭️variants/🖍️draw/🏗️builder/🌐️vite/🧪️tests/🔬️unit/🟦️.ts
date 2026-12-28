import { expect, test } from "bun:test";
import { resolve } from "node:path";
import config from "../../🟦️.ts";

test("Draw copies only referenced shared assets", async () => {
  const old = { ...process.env };
  try {
    process.env.SEMIO_PLUGIN = "draw";
    process.env.SEMIO_BUILD_MODE = "release";
    process.env.SEMIO_VITE_CACHE_DIRECTORY = resolve(process.cwd(), ".cache/b/p/m/vite/test");
    const built = await config({ command: "build", mode: "release" });
    const names = (built.plugins ?? []).flat(Infinity).filter(Boolean).map(plugin => (plugin as { name?: string }).name);
    expect(names).toContain("semio-referenced-assets-build");
    expect(names).not.toContain("ui-assets-build");
  } finally {
    for (const key of ["SEMIO_PLUGIN", "SEMIO_BUILD_MODE", "SEMIO_VITE_CACHE_DIRECTORY"]) { if (old[key] === undefined) delete process.env[key]; else process.env[key] = old[key]; }
  }
});
