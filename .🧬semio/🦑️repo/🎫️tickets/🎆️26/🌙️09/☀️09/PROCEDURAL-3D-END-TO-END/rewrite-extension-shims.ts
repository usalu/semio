/** 🔁️ Copies a staged extension module directory and rewrites its preview2 shim imports exactly as the installed extensions are, so the probe can serve it at the installed URLs; usage: rewrite-extension-shims.ts FROM TO */
import { cpSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { rewritePreview2ShimImportSource, PREVIEW2_VENDOR_RELATIVE } from "@semio-tech/framework-plugin/browser-bundle/imports";
import { MODULE_PLUGIN_ROUTE } from "@semio-tech/plugin-registry/deployment";

const [from, to] = process.argv.slice(2).map(path => resolve(path));
mkdirSync(to, { recursive: true });
for (const name of readdirSync(from)) {
  if (name.endsWith(".js") && !name.startsWith("🟨")) writeFileSync(join(to, name), rewritePreview2ShimImportSource(readFileSync(join(from, name), "utf8"), `../..${MODULE_PLUGIN_ROUTE}/${PREVIEW2_VENDOR_RELATIVE}/`));
  else cpSync(join(from, name), join(to, name), { recursive: true });
}
