import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";
import { createServer as createViteServer } from "vite";
import { hostBuildPlugins } from "@semio-tech/ui-react/build-tooling";
import { managedWasmPackagesVitePluginV1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

test("Vite serves only the declared held Wasm file outside its source root", async () => {
  const box = realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "managed-wasm-")));
  const source = join(box, "source");
  const root = join(box, "held", "engine");
  const entry = join(root, fixture.files[0]!);
  const bytes = Uint8Array.from(fixture.wasm);
  try {
    mkdirSync(source);
    for (const row of fixture.requests) {
      const file = join(box, row.file);
      mkdirSync(dirname(file), { recursive: true });
      writeFileSync(file, bytes);
    }
    writeFileSync(entry, 'export const wasm = new URL("./engine_bg.wasm", import.meta.url);');
    const plugin = managedWasmPackagesVitePluginV1([{ packageName: fixture.packageName, root, entry, files: fixture.files, entrypoint: "generated" }]);
    expect(plugin.resolveId?.(fixture.packageName)).toBe(entry);
    const vite = await createViteServer({
      configFile: false,
      root: source,
      logLevel: "silent",
      plugins: hostBuildPlugins([plugin]),
      optimizeDeps: { noDiscovery: true },
      server: { middlewareMode: true, watch: null, fs: { allow: [source] } },
    });
    const http = createServer(vite.middlewares);
    try {
      await new Promise<void>((ready, reject) => {
        http.once("error", reject);
        http.listen(0, "127.0.0.1", ready);
      });
      const address = http.address();
      if (!address || typeof address === "string") throw Error("Vite listener required");
      const wasm = join(root, fixture.files[1]!);
      const allowed = new Set(fixture.files.map(file => relative(box, join(root, file)).replaceAll("\\", "/")));
      for (const row of fixture.requests) {
        const path = join(box, row.file).replaceAll("\\", "/");
        const response = await fetch(`http://127.0.0.1:${address.port}/@fs/${path.replace(/^\//u, "")}`);
        expect(response.status, row.file).toBe(row.status);
        expect(response.ok, row.file).toBe(allowed.has(row.file));
        if (row.file === relative(box, wasm).replaceAll("\\", "/")) {
          expect(response.headers.get("content-type")).toContain("application/wasm");
          const served = await response.arrayBuffer();
          expect(Array.from(new Uint8Array(served))).toEqual(fixture.wasm);
          expect(WebAssembly.validate(served)).toBe(true);
        } else {
          await response.body?.cancel();
        }
      }
    } finally {
      await vite.close();
      await new Promise<void>(ready => http.close(() => ready()));
    }
  } finally {
    rmSync(box, { recursive: true, force: true });
  }
});
