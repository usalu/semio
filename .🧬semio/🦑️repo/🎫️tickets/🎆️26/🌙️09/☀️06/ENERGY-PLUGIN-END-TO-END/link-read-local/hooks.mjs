import { registerHooks } from "node:module";
import { existsSync, statSync } from "node:fs";
import { fileURLToPath } from "node:url";

const file = (url) => { const path = fileURLToPath(url); return existsSync(path) && statSync(path).isFile(); };

registerHooks({
  resolve(specifier, context, next) {
    if (specifier.startsWith(".") && context.parentURL) {
      const base = new URL(specifier, context.parentURL).href;
      if (!file(base)) for (const suffix of [".ts", ".tsx", "/index.ts"]) if (file(base + suffix)) return next(base + suffix, context);
    }
    return next(specifier, context);
  },
  load(url, context, next) {
    if (url.endsWith(".json")) return next(url, { ...context, importAttributes: { type: "json" } });
    return next(url, context);
  },
});
