console.error("preload running");

import { plugin } from "bun";
import { readFileSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { createRequire } from "node:module";
const root = process.cwd();
const lock = Bun.JSONC.parse(readFileSync(resolve(root, "bun.lock"), "utf8"));
const workspaces = new Map(Object.entries(lock.workspaces).map(([path, value]: [string, any]) => [value.name, path]));
const require = createRequire(resolve(import.meta.dir, "🗑️generated/cad-runtime/package.json"));
plugin({ name: "ticket-workspace-resolver", setup(build) {
  build.onResolve({ filter: /@semio-tech/ }, ({ path }) => {
    if (path.startsWith("node:") || path.startsWith("bun:")) return;
    const parts = path.split("/");
    const name = path.startsWith("@") ? parts.slice(0, 2).join("/") : parts[0];
    const workspace = workspaces.get(name);
    console.error("resolve", path, workspace);

    if (workspace !== undefined) {
      const folder = resolve(root, workspace);
      const manifest = JSON.parse(readFileSync(resolve(folder, "package.json"), "utf8"));
      const subpath = path.slice(name.length);
      const key = subpath ? `.${subpath}` : ".";
      let target = typeof manifest.exports === "string" && key === "." ? manifest.exports : manifest.exports?.[key];
      if (target && typeof target === "object") target = target.import ?? target.default ?? target.types;
      if (typeof target !== "string") throw new Error(`Missing export ${path} in ${folder}/package.json`);
      return { path: resolve(folder, target) };
    }
    try { return { path: require.resolve(path) }; } catch { return; }
  });
}});
