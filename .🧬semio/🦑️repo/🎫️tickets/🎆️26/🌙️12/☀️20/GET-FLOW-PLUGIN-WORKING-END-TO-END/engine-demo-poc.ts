import { createHash } from "node:crypto";
import { mkdir, mkdtemp } from "node:fs/promises";
import { dirname, extname, join, relative, resolve, sep } from "node:path";

const generated = join(import.meta.dir, "🗑️generated");
const engineFiles = {
  "flow/flow_core_bg.wasm": "1d3230b442ebd16d77911e8de1c207f77af2caae105b3db7b2fcf11fee96deec",
  "graph/framework_os_node_graph_bg.wasm": "a71098f4f7d40084981c46262d4f0bced95c9f099771756da6777fade7cb691b",
  "editor/framework_editor_bg.wasm": "88ef8d473afe9eb816d5225d87dc6c961ecaddcd54b362d3ea16499c888ea9f8",
};
const files = [
  "index.html", "demo.js", "fixture.json",
  "flow/flow_core.js", "graph/framework_os_node_graph.js", "editor/framework_editor.js",
  ...Object.keys(engineFiles),
];
const mime: Record<string, string> = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".json": "application/json",
  ".wasm": "application/wasm",
};
const sha256 = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

async function build(address: string): Promise<void> {
  const origin = new URL(address);
  if (origin.protocol !== "http:" || origin.hostname !== "127.0.0.1" || origin.username || origin.password || origin.pathname !== "/") {
    throw new Error("Provide the original loopback engine demo URL");
  }
  const outputs = await Promise.all(files.map(async (name) => {
    const response = await fetch(new URL(name === "index.html" ? "./" : name, origin), { redirect: "error", signal: AbortSignal.timeout(15000) });
    if (!response.ok) throw new Error(`${name} returned HTTP ${response.status}`);
    let bytes = new Uint8Array(await response.arrayBuffer());
    if (name === "index.html") {
      const html = new TextDecoder().decode(bytes);
      if (!html.includes('src="/demo.js"')) throw new Error("Expected the engine demo entry script");
      bytes = new TextEncoder().encode(html.replace('src="/demo.js"', 'src="./demo.js"'));
    }
    if (name === "demo.js") {
      const source = new TextDecoder().decode(bytes);
      const routes = ["/flow/flow_core.js", "/graph/framework_os_node_graph.js", "/editor/framework_editor.js", "/fixture.json"];
      if (!routes.every((route) => source.includes(`"${route}"`))) throw new Error("Expected the engine demo's four local asset URLs");
      bytes = new TextEncoder().encode(routes.reduce((content, route) => content.replaceAll(`"${route}"`, `".${route}"`), source));
    }
    const digest = sha256(bytes);
    if (Object.hasOwn(engineFiles, name)) {
      if (digest !== engineFiles[name as keyof typeof engineFiles] || !WebAssembly.validate(bytes)) throw new Error(`${name} differs from the verified engine`);
    }
    return { name, bytes, sha256: digest };
  }));
  await mkdir(generated, { recursive: true });
  const directory = await mkdtemp(join(generated, "flow-engine-poc-"));
  await Promise.all(outputs.map(async ({ name, bytes }) => {
    const path = join(directory, name);
    await mkdir(dirname(path), { recursive: true });
    await Bun.write(path, bytes);
  }));
  await Bun.write(join(directory, "engine-proof.json"), JSON.stringify({
    version: 1,
    kind: "flow-engine-demonstration",
    files: outputs.map(({ name, bytes, sha256 }) => ({ name, bytes: bytes.byteLength, sha256 })),
  }, null, 2) + "\n");
  console.log(directory);
}

function serve(directory: string): void {
  const root = resolve(directory), item = relative(generated, root);
  if (!item.startsWith("flow-engine-poc-") || item.includes(sep)) throw new Error("Provide a generated engine demo folder from this ticket");
  const prefix = "/proof/engines/";
  const served = new Set([...files, "engine-proof.json"]);
  const server = Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    fetch(request) {
      const pathname = new URL(request.url).pathname;
      if (!pathname.startsWith(prefix)) return new Response("Not found", { status: 404 });
      const name = pathname.slice(prefix.length) || "index.html";
      if (!served.has(name)) return new Response("Not found", { status: 404 });
      const file = Bun.file(join(root, name));
      return new Response(file, { headers: { "content-type": mime[extname(name)]! } });
    },
  });
  console.log(new URL(prefix, server.url).href);
}

const [mode, input] = process.argv.slice(2);
if (!input || (mode !== "--build" && mode !== "--serve")) throw new Error("Use --build <loopback-url> or --serve <generated-folder>");
if (mode === "--build") await build(input);
else serve(input);
