/** 🧩 Verifies the actual deferred source routes with Vite's output graph. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { build } from "vite";

const elements = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements");
const workspace = resolve(elements, "🔗️HubConnection/🏛️workspace/🟦️.tsx");
const entry = resolve(elements, "🔗️HubConnection/🏛️workspace/⏳️deferred/🟦️.tsx");
const shell = await readFile(resolve(elements, "🏛️ShellHost/🟦️.tsx"), "utf8");
assert(shell.includes('from "../🔗️HubConnection/🏛️workspace/⏳️deferred/🟦️.tsx"'));
assert(!shell.includes('from "../🔗️HubConnection/🏛️workspace/🟦️.tsx"'));

const bundle = await build({ configFile: false, publicDir: false, logLevel: "silent", build: {
  write: false,
  rollupOptions: {
    input: entry,
    preserveEntrySignatures: "strict",
    external: (source, importer) => source !== entry && source !== workspace && !(importer === entry && source === "../🟦️.tsx"),
    output: { entryFileNames: "assets/entry-[hash].js", chunkFileNames: "assets/chunk-[hash].js" },
  },
} });
assert(!Array.isArray(bundle));
const chunks = bundle.output.filter(part => part.type === "chunk");
const main = chunks.find(part => part.isEntry && part.facadeModuleId === entry);
const deferred = chunks.find(part => part.isDynamicEntry && part.facadeModuleId === workspace);
assert(main && deferred, JSON.stringify(chunks.map(part => ({ facade: part.facadeModuleId, entry: part.isEntry, dynamic: part.isDynamicEntry, imports: part.dynamicImports }))));
assert(main.dynamicImports.includes(deferred.fileName));
assert(!main.imports.includes(deferred.fileName));
assert(!Object.hasOwn(main.modules, workspace));
console.log(JSON.stringify({ entry: main.fileName, workspace: deferred.fileName, staticWorkspace: false, scope: "workspace dependency boundary with other packages external" }));
