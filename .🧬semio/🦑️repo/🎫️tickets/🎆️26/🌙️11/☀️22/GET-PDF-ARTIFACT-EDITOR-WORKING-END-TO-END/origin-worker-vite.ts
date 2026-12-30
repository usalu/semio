import { existsSync, realpathSync } from "node:fs";
import { isAbsolute, join } from "node:path";
import type { Plugin, ResolvedConfig } from "vite";
import { normalizePath } from "vite";

export const ORIGIN_WORKER_PATH = "/semio-origin-worker.js";
const outputName = ORIGIN_WORKER_PATH.slice(1);

/** 👷️ Emits one same-origin root module entry for the shared service-worker implementation. */
export function originWorkerVitePlugin(entry: string): Plugin {
  if (!isAbsolute(entry)) throw Error("origin worker entry must be an absolute build-owned path");
  const source = normalizePath(realpathSync(entry));
  let config: ResolvedConfig;
  return {
    name: "semio-origin-worker-entry",
    configResolved(value) {
      config = value;
      if (config.plugins.filter(plugin => plugin.name === "semio-origin-worker-entry").length !== 1) throw Error("duplicate origin worker owner");
      if (config.base !== "/") throw Error("origin worker requires origin-root Vite base");
      if (config.publicDir && existsSync(join(config.publicDir, outputName))) throw Error("origin worker collides with public asset");
    },
    buildStart() {
      if (config.command === "build") this.emitFile({ type: "chunk", id: source, fileName: outputName, preserveSignature: "strict" });
    },
    generateBundle(_options, bundle) {
      const entryChunk = bundle[outputName];
      if (!entryChunk || entryChunk.type !== "chunk" || !entryChunk.isEntry || normalizePath(entryChunk.facadeModuleId ?? "") !== source) this.error("origin worker output missing or replaced");
      const seen = new Set<string>();
      const visit = (name: string) => {
        if (seen.has(name)) return;
        seen.add(name);
        const chunk = bundle[name];
        if (!chunk || chunk.type !== "chunk") this.error(`origin worker dependency is not a same-build chunk: ${name}`);
        for (const child of [...chunk.imports, ...chunk.dynamicImports]) {
          if (isAbsolute(child) || child.includes("\\") || child.startsWith("../") || !bundle[child]) this.error(`origin worker dependency escapes output graph: ${child}`);
          visit(child);
        }
      };
      visit(outputName);
    },
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        const url = new URL(req.url ?? "/", "http://vite.invalid");
        if (url.pathname !== ORIGIN_WORKER_PATH) return next();
        if (url.search || !["GET", "HEAD"].includes(req.method ?? "")) { res.statusCode = 400; return res.end(); }
        const moduleUrl = "/@fs/" + source.split("/").map(encodeURIComponent).join("/");
        res.setHeader("Content-Type", "text/javascript; charset=utf-8");
        res.setHeader("Cache-Control", "no-store");
        return res.end(req.method === "HEAD" ? undefined : `import ${JSON.stringify(moduleUrl)};\n`);
      });
    },
  };
}
