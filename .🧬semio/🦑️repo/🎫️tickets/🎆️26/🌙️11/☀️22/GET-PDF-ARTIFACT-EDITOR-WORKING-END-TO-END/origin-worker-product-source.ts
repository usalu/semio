import { existsSync, realpathSync } from "node:fs";
import { isAbsolute, join } from "node:path";
import type { OwnedBuildPlugin } from "@semio-tech/ui-react/build-tooling";

/** 👷️ Emits the shared broker as the origin-root service worker. */
export function originWorkerVitePlugin(entry: string, workerPath: string): OwnedBuildPlugin {
  if (!isAbsolute(entry) || !/^\/[A-Za-z0-9._-]+\.js$/u.test(workerPath)) throw Error("invalid origin worker entry or path");
  const source = realpathSync(entry).replace(/\\/gu, "/"), outputName = workerPath.slice(1);
  let config: Parameters<NonNullable<OwnedBuildPlugin["configResolved"]>>[0];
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
    generateBundle: { handler(_options, bundle) {
      const entryChunk = bundle[outputName];
      if (!entryChunk || entryChunk.type !== "chunk" || !entryChunk.isEntry || (entryChunk.facadeModuleId ?? "").replace(/\\/gu, "/") !== source) this.error("origin worker output missing or replaced");
      const seen = new Set<string>();
      const visit = (name: string) => {
        if (seen.has(name)) return;
        seen.add(name);
        const chunk = bundle[name];
        if (!chunk || chunk.type !== "chunk" || !chunk.imports || !chunk.dynamicImports) this.error(`origin worker dependency is not a same-build chunk: ${name}`);
        for (const child of [...chunk.imports, ...chunk.dynamicImports]) {
          if (isAbsolute(child) || child.includes("\\") || child.startsWith("../") || !bundle[child]) this.error(`origin worker dependency escapes output graph: ${child}`);
          visit(child);
        }
      };
      visit(outputName);
    } },
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        const url = new URL(req.url ?? "/", "http://vite.invalid");
        if (url.pathname !== workerPath) return next();
        if (url.search || !["GET", "HEAD"].includes(req.method ?? "")) { res.statusCode = 400; res.end(); return; }
        const moduleUrl = "/@fs/" + source.split("/").map(encodeURIComponent).join("/");
        res.setHeader("Content-Type", "text/javascript; charset=utf-8");
        res.setHeader("Cache-Control", "no-store");
        res.end(req.method === "HEAD" ? undefined : `import ${JSON.stringify(moduleUrl)};\n`);
      });
    },
  };
}
