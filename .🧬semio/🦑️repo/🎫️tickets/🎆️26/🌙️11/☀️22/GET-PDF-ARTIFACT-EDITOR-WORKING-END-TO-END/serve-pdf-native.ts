import { writeFile } from "node:fs/promises";
import { createReadStream } from "node:fs";
import type { Plugin } from "vite";
import { createRequire } from "node:module";
import { join } from "node:path";

/** 🧭️ Native PDF 1.7 dev host: the managed Vite service shape (middleware-mode server on one shared listener) without the repo graph.
 * Usage: `bun serve-pdf-native.ts` from the workspace root; serves http://127.0.0.1:6260/.
 * @see ./🌐️pdf-browser-journey.md */

const root = process.cwd();
const hubUrl = process.env.PDF_CONNECTED_HUB_URL ?? "";
const variant = hubUrl ? "s" : "stdio-pdf-1-7";
const port = Number(process.env.S_OS_PORT ?? 6260);
const owner = join(root, "✏️s/🧑‍💻dev/🎭️variants", hubUrl ? "🌍️gis" : "📘️stdio-pdf");
const dataRoot = hubUrl ? join(import.meta.dir, "🗑️generated", "connected-browser") : join(root, ".cache/b/p/m");
Object.assign(process.env, { SEMIO_PLUGIN: variant, SEMIO_RENDERER: "react", SEMIO_BUILD_MODE: "prototype", VITE_SEMIO_PLUGIN: variant, VITE_SEMIO_RENDERER: "react", VITE_SEMIO_APP_ID: hubUrl ? "" : "s.stdio.pdf@1.7/*#editor", SEMIO_VITE_HMR: "0", S_LOCAL_ONLY: hubUrl ? "0" : "1", S_OS_PORT: String(port), S_HUB_URL: hubUrl, S_DATA_DIR: process.env.S_DATA_DIR ?? join(dataRoot, "stdio-pdf-data"), SEMIO_VITE_CACHE_DIRECTORY: process.env.SEMIO_VITE_CACHE_DIRECTORY ?? join(dataRoot, "stdio-pdf-preview-vite") });
const { createServer } = createRequire(join(root, "package.json"))("vite") as typeof import("vite");
const plugins: Plugin[] = [];
if (process.env.PDF_ISOLATED_EDITOR === "1") {
  const generated = join(import.meta.dir, "🗑️generated", process.env.PDF_EDITOR_DIAGNOSTIC_DIR ?? "isolated-editor");
  plugins.push({
    name: "isolated-pdf-editor",
    enforce: "pre",
    configureServer(host) {
      host.middlewares.use(function isolatedEditor(request, response, next) {
        const path = decodeURIComponent(new URL(request.url ?? "/", "http://localhost").pathname);
        const file = path.split("/").at(-1) ?? "";
        const editor = path.includes("/📘️stdio-pdf/") && /^semio_hub_stdio_pdf_1_7_editors_component(?:\.js|\.core\d*\.wasm)$/u.test(file);
        const worker = path.endsWith("/🧵️shard/🟨️shard-worker.js");
        if (!editor && !worker) return next();
        response.setHeader("Content-Type", file.endsWith(".wasm") ? "application/wasm" : "text/javascript");
        response.setHeader("Cache-Control", "no-store");
        response.setHeader("X-PDF-Editor-Probe", "isolated");
        createReadStream(join(generated, file)).on("error", next).pipe(response);
      });
    },
  });
}
if (process.env.PDF_PRIVATE_ACTIVATION_ROOT && (hubUrl || process.env.PDF_ISOLATED_EDITOR === "1")) throw new Error("Private PDF activation cannot use connected or isolated editor overrides");
const configFile = process.env.PDF_PRIVATE_ACTIVATION_ROOT
  ? join(import.meta.dir, "vite-private-pdf.ts")
  : hubUrl && process.env.PDF_CONNECTED_ASSETS_ROOT
  ? join(import.meta.dir, "vite-connected-space.ts")
  : join(owner, "🏗️builder/🌐️vite/🟦️.ts");
const server = await createServer({ plugins, mode: "prototype", configFile, configLoader: "native", server: { host: "127.0.0.1", port, strictPort: true, hmr: false } });
if (port === 0) {
  const listener = server.httpServer;
  if (!listener) throw new Error("Vite did not create an HTTP listener");
  await new Promise<void>((resolve, reject) => {
    listener.once("error", reject);
    listener.listen(0, "127.0.0.1", () => {
      listener.off("error", reject);
      resolve();
    });
  });
} else await server.listen();
if (process.env.PDF_ISOLATED_EDITOR === "1") {
  const chain = server.middlewares.stack;
  const index = chain.findIndex(entry => typeof entry.handle === "function" && entry.handle.name === "isolatedEditor");
  if (index < 0) throw new Error("Private editor middleware missing");
  chain.unshift(...chain.splice(index, 1));
}
const binding = server.httpServer?.address();
if (!binding || typeof binding === "string") throw new Error("Vite did not bind a TCP port");
const url = `http://127.0.0.1:${binding.port}/`;
if (process.env.PDF_HOST_READY) await writeFile(process.env.PDF_HOST_READY, url);
console.log(`PDF editor dev host ready on ${url}`);
