import { strict as assert } from "node:assert";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createServer } from "node:http";
import { once } from "node:events";
import { installedProceduralVite } from "./installed-procedural-vite.ts";
import { developmentRuntimeRoot } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";

const scratch = await mkdtemp(join(import.meta.dir, "🗑️generated", "host-test-"));
const paths = "/🔌️plugin-modules/🌀️procedural/";
const file = "semio_hub_procedural_component.core.wasm";
const bytes = Uint8Array.of(0, 97, 115, 109, 1, 0, 0, 0);
try {
  for (const renderer of ["react", "wgpu"] as const) {
    const root = join(developmentRuntimeRoot(scratch, "generation3d", "prototype", renderer), "components", "🌀️procedural");
    await mkdir(root, { recursive: true });
    await writeFile(join(root, file), bytes);
    await writeFile(join(root, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: "development-component:procedural", files: [file] }));
    const server = createServer();
    const extensions = [
      { root: join(scratch, renderer + "-brep"), route: "/🧩️extension-modules/🧊️flow-extension-brep/", base: "semio_s_plugin_flow_brep_component" },
      { root: join(scratch, renderer + "-math"), route: "/🧩️extension-modules/🧮️flow-extension-math/", base: "semio_s_plugin_flow_math_component" },
      { root: join(scratch, renderer + "-flow"), route: "/🔌️plugin-modules/🌊️flow/", base: "semio_hub_flow_component" },
    ];
    const preferredBrep = join(scratch, renderer + "-brep-receipted");
    const plugin = installedProceduralVite(renderer, scratch, undefined, extensions[0].root, extensions[1].root, extensions[2].root, preferredBrep);
    assert.equal(typeof plugin.configureServer, "function");
    (plugin.configureServer as Function)({ middlewares: { use: (handle: Function) => server.on("request", (req, res) => handle(req, res, () => res.writeHead(418).end())) } });
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    try {
      const address = server.address();
      assert.ok(address && typeof address === "object");
      const url = "http://127.0.0.1:" + address.port;
      const response = await fetch(url + paths + file);
      assert.equal(response.status, 200);
      assert.equal(response.headers.get("content-type"), "application/wasm");
      assert.deepEqual(new Uint8Array(await response.arrayBuffer()), bytes);
      const head = await fetch(url + paths + file, { method: "HEAD" });
      assert.equal(head.headers.get("content-length"), String(bytes.length));
      assert.equal((await head.arrayBuffer()).byteLength, 0);
      assert.equal((await fetch(url + paths + file, { method: "POST" })).status, 405);
      assert.equal((await fetch(url + paths + ".semio-artifact.json")).status, 404);
      assert.equal((await fetch(url + "/index.html")).status, 418);
      const extraCore = "semio_hub_procedural_component.core2.wasm";
      await writeFile(join(root, extraCore), bytes);
      assert.equal((await fetch(url + paths + extraCore)).status, 404);
      await writeFile(join(root, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: "development-component:procedural", files: [file, extraCore] }));
      assert.deepEqual(new Uint8Array(await (await fetch(url + paths + extraCore)).arrayBuffer()), bytes);
      for (const extension of extensions) {
        const core = extension.base + ".core.wasm";
        const route = url + extension.route;
        assert.equal((await fetch(route + core)).status, 418);
        await mkdir(extension.root, { recursive: true });
        await writeFile(join(extension.root, core), bytes);
        await writeFile(join(extension.root, extension.base + ".js"), "export default 1;");
        await writeFile(join(extension.root, "🌉️bridge.js"), "export default 2;");
        if (extension.root === extensions[2].root) await writeFile(join(extension.root, "🧾️receipt.json"), "fixture receipt");
        assert.equal((await fetch(route + core)).status, 418);
        await writeFile(join(extension.root, "🧾️native-compiler-evidence.json"), "{}");
        const response = await fetch(route + core);
        assert.equal(response.headers.get("content-type"), "application/wasm");
        assert.deepEqual(new Uint8Array(await response.arrayBuffer()), bytes);
        assert.equal((await fetch(route + "🧾️native-compiler-evidence.json")).status, 404);
        const receipt = await fetch(route + "🧾️receipt.json");
        if (extension.root === extensions[2].root) assert.equal(await receipt.text(), "fixture receipt");
        else assert.equal(receipt.status, 404);
      }
      const [brep] = extensions;
      const core = brep.base + ".core.wasm";
      const brepUrl = url + brep.route + core;
      const updated = Uint8Array.of(...bytes, 1);
      await mkdir(preferredBrep);
      await writeFile(join(preferredBrep, core), updated);
      await writeFile(join(preferredBrep, brep.base + ".js"), "export default 3;");
      await writeFile(join(preferredBrep, "🌉️bridge.js"), "export default 4;");
      await writeFile(join(preferredBrep, "🧾️receipt.json"), "fixture receipt");
      await writeFile(join(preferredBrep, "🧾️sources.json"), "fixture sources");
      assert.deepEqual(new Uint8Array(await (await fetch(brepUrl)).arrayBuffer()), bytes);
      await writeFile(join(preferredBrep, "🧾️native-compiler-evidence.json"), "{}");
      assert.deepEqual(new Uint8Array(await (await fetch(brepUrl)).arrayBuffer()), updated);
    } finally { server.closeAllConnections(); await new Promise<void>(resolve => server.close(() => resolve())); }
  }
} finally { await rm(scratch, { recursive: true, force: true }); }
console.log("[DEBUG] Verified installed module GET, HEAD, inventory and delegation on both native development hosts");
