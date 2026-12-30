import { resolve, join } from "node:path";
import { readFile } from "node:fs/promises";

const root = resolve(import.meta.dir, "../../../../../../..");
const assets = join(root, ".cache/b/p/m/browser/release");
const locations = {
  flow: join(assets, "flow"),
  graph: join(assets, "wasm-packages/0eac234ec2c308c96333b196"),
  editor: join(assets, "wasm-packages/901f7777ac37d0b41cc143fe"),
};
const allowed = {
  flow: ["flow_core.js", "flow_core_bg.wasm"],
  graph: ["framework_os_node_graph.js", "framework_os_node_graph_bg.wasm"],
  editor: ["framework_editor.js", "framework_editor_bg.wasm"],
};
const [html, client, fixture] = await Promise.all([
  readFile(join(import.meta.dir, "engine-demo.html")),
  readFile(join(import.meta.dir, "engine-demo-client.js")),
  readFile(join(import.meta.dir, "engine-demo.json")),
]);
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: Number(process.env.FLOW_ENGINE_DEMO_PORT ?? 0),
  async fetch(request) {
    const path = new URL(request.url).pathname;
    if (path === "/") return new Response(html, { headers: { "content-type": "text/html; charset=utf-8" } });
    if (path === "/demo.js") return new Response(client, { headers: { "content-type": "text/javascript" } });
    if (path === "/fixture.json") return new Response(fixture, { headers: { "content-type": "application/json" } });
    const match = /^\/(flow|graph|editor)\/([^/]+)$/.exec(path);
    if (!match) return new Response("Not found", { status: 404 });
    const [, kind, name] = match;
    if (!allowed[kind as keyof typeof allowed].includes(name)) return new Response("Not found", { status: 404 });
    try {
      return new Response(await readFile(join(locations[kind as keyof typeof locations], name)), {
        headers: { "content-type": name.endsWith(".wasm") ? "application/wasm" : "text/javascript" },
      });
    } catch {
      return new Response("Unavailable", { status: 404 });
    }
  },
});
console.log("Flow engine demonstration: " + server.url);
