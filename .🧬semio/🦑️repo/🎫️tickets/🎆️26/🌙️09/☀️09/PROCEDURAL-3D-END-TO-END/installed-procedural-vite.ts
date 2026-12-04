import { existsSync, readdirSync, readFileSync } from "node:fs";
import { open } from "node:fs/promises";
import { extname, join } from "node:path";
import type { Plugin } from "vite";
import { developmentRuntimeRoot } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts";

const requesterPrefix = "/🔌️plugin-modules/🌀️procedural/";
const flowPrefix = "/🔌️plugin-modules/🌊️flow/";
const brepPrefix = "/🧩️extension-modules/🧊️flow-extension-brep/";
const mathPrefix = "/🧩️extension-modules/🧮️flow-extension-math/";
const extensionVendorPrefix = "/🧩️extension-modules/🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/";
const productVendorPrefix = "/🔌️plugin-modules/🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/";

const candidateFiles = (directory: string, base: string) => {
  const witness = join(directory, "🧾️diagnostic-provider.json");
  let pinned: Set<string> | undefined;
  if (existsSync(witness)) {
    const owner = /^semio_s_plugin_flow_(brep|math)_component$/u.exec(base)?.[1];
    const record = JSON.parse(readFileSync(witness, "utf8"));
    if (!owner || record.version !== 1 || record.extensionId !== "flow-extension-" + owner ||
        !Array.isArray(record.files) || !record.files.every((name: unknown) => typeof name === "string")) {
      throw Error("Unexpected diagnostic provider identity");
    }
    pinned = new Set(record.files);
  } else if (!["🧾️native-compiler-evidence.json", ".semio-artifact.json"].some(name => existsSync(join(directory, name)))) return;
  const support = new Set(["🌉️bridge.js", "🟨️.js", "🛂️.descriptor.semio", "🔣️.json", "🧾️receipt.json", base + ".js"]);
  const files = new Set(readdirSync(directory).filter(name =>
    (!pinned || pinned.has(name)) && (support.has(name) || (name.startsWith(base) && /^\.core[0-9]*\.wasm$/u.test(name.slice(base.length))))));
  for (const name of ["🌉️bridge.js", base + ".js", base + ".core.wasm"]) {
    if (!files.has(name)) throw Error("Incomplete local component module " + name);
  }
  return files;
};

const brepFiles = (root: string) => candidateFiles(root, "semio_s_plugin_flow_brep_component");

const receiptedBrepFiles = (root: string) => {
  const complete = ["🧾️receipt.json", "🧾️sources.json", "🧾️native-compiler-evidence.json"].every(name => existsSync(join(root, name)));
  return complete ? brepFiles(root) : undefined;
};

const requesterFiles = (directory: string) => {
  const marker = join(directory, ".semio-artifact.json");
  if (!existsSync(marker)) return;
  const manifest = JSON.parse(readFileSync(marker, "utf8"));
  if (manifest.owner !== "development-component:procedural") throw Error("Unexpected local procedural component owner");
  return new Set<string>(manifest.files);
};

/** 📦 Serves installed browser candidates at their ordinary development module URLs. */
export function installedProceduralVite(
  renderer: "react" | "wgpu", workspace = process.cwd(), runtimeRoot?: string, brepRoot?: string, mathRoot?: string, flowRoot?: string, preferredBrepRoot?: string,
): Plugin {
  const runtime = runtimeRoot ?? developmentRuntimeRoot(workspace, "generation3d", "prototype", renderer);
  const requester = join(runtime, "components", "🌀️procedural");
  const mime: Record<string, string> = { ".wasm": "application/wasm", ".js": "text/javascript", ".json": "application/json" };
  return {
    name: "generation3d-installed-procedural",
    enforce: "pre",
    configureServer(server) {
      const routes: { prefix: string; root: string; read: typeof requesterFiles; files?: Set<string> }[] = [
        { prefix: requesterPrefix, root: requester, read: requesterFiles },
      ];
      if (flowRoot) routes.push({ prefix: flowPrefix, root: flowRoot, read: root => candidateFiles(root, "semio_hub_flow_component") });
      if (preferredBrepRoot) routes.push({ prefix: brepPrefix, root: preferredBrepRoot, read: receiptedBrepFiles });
      if (brepRoot) routes.push({ prefix: brepPrefix, root: brepRoot, read: brepFiles });
      if (mathRoot) routes.push({ prefix: mathPrefix, root: mathRoot, read: root => candidateFiles(root, "semio_s_plugin_flow_math_component") });
      server.middlewares.use(async (request, response, next) => {
        const raw = request.url ?? "";
        const query = raw.indexOf("?");
        let pathname: string;
        try { pathname = decodeURIComponent(query === -1 ? raw : raw.slice(0, query)); }
        catch { response.writeHead(400).end(); return; }
        if ((brepRoot || preferredBrepRoot || mathRoot) && pathname.startsWith(extensionVendorPrefix)) {
          const relative = pathname.slice(extensionVendorPrefix.length);
          if (relative.split("/").some(part => part === "." || part === ".." || part.includes("\\"))) {
            response.writeHead(404).end(); return;
          }
          request.url = encodeURI(productVendorPrefix + relative) + (query === -1 ? "" : raw.slice(query));
          return next();
        }
        const route = routes.find(route => {
          if (!pathname.startsWith(route.prefix)) return false;
          if (!route.files || route.prefix === requesterPrefix) route.files = route.read(route.root);
          return route.files !== undefined;
        });
        if (!route?.files) return next();
        const name = pathname.slice(route.prefix.length);
        if (!route.files.has(name) || name.includes("/") || name.includes("\\") || name.startsWith(".")) {
          response.writeHead(404).end(); return;
        }
        if (request.method !== "GET" && request.method !== "HEAD") { response.writeHead(405).end(); return; }
        try {
          const file = await open(join(route.root, name), "r");
          try {
            response.writeHead(200, { "Content-Type": mime[extname(name)] ?? "application/octet-stream", "Content-Length": (await file.stat()).size, "Cache-Control": "no-store" });
            if (request.method === "HEAD") { await file.close(); response.end(); return; }
            const stream = file.createReadStream();
            response.on("close", () => stream.destroy());
            stream.on("error", () => response.destroy()).pipe(response);
          } catch (error) { await file.close(); throw error; }
        } catch (error) { next(error); }
      });
    },
  };
}
