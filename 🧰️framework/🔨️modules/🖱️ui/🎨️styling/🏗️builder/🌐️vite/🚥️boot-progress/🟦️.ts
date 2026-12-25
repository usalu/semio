/** 🚥️ Vite: injects the boot progress script into the host page and, once the site is written, the sizes of the files its first screen waits for. */
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { resolve, sep } from "node:path";
import type { OwnedBuildPlugin } from "../../../../🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts";
import { bootProgressScript, type BootFile, type BootRequirement } from "../../../../../🚥️boot-progress/🟦️.ts";

const FILES_PLACEHOLDER = "[]/*semio-boot-files*/";

/** 🕸️ The chunks the entry runs before the first screen: its static imports and its direct dynamic imports with theirs. */
export function bootChunkNames(chunks: Readonly<Record<string, { readonly isEntry?: boolean; readonly imports?: readonly string[]; readonly dynamicImports?: readonly string[] }>>): string[] {
  const names = new Set<string>();
  const add = (name: string) => {
    if (names.has(name) || !chunks[name]) return;
    names.add(name);
    for (const imported of chunks[name]!.imports ?? []) add(imported);
  };
  const entries = Object.keys(chunks).filter((name) => chunks[name]!.isEntry);
  for (const entry of entries) add(entry);
  for (const entry of entries) for (const imported of chunks[entry]!.dynamicImports ?? []) add(imported);
  return [...names].sort();
}

/** 🔌️ The boot progress of a host that requires `requirements` and is usable once `ready` matches. */
export function bootProgressVitePlugin({ requirements, ready }: { readonly requirements: readonly BootRequirement[]; readonly ready: string }): OwnedBuildPlugin {
  let outDir = "";
  let chunks: string[] = [];
  return {
    name: "semio-boot-progress",
    configResolved(config) {
      outDir = resolve(config.root, config.build.outDir);
    },
    generateBundle: {
      handler(_options, bundle) {
        chunks = bootChunkNames(bundle as Parameters<typeof bootChunkNames>[0]);
      },
    },
    transformIndexHtml: {
      order: "post",
      handler: () => ({ tags: [{ tag: "script", children: bootProgressScript(requirements, ready, FILES_PLACEHOLDER), injectTo: "body-prepend" }] }),
    },
    closeBundle: {
      order: "post",
      sequential: true,
      handler() {
        if (!outDir || !existsSync(outDir)) return;
        const modules = resolve(outDir, "🔌️plugin-modules");
        const cores = existsSync(modules) ? (readdirSync(modules, { recursive: true }) as string[]).filter((name) => name.endsWith(".wasm.gz.bin")).map((name) => `🔌️plugin-modules/${name.split(sep).join("/")}`) : [];
        const files: BootFile[] = [...chunks, ...cores.sort()].filter((path) => existsSync(resolve(outDir, path))).map((path) => [path, statSync(resolve(outDir, path)).size]);
        for (const name of readdirSync(outDir).filter((name) => name.endsWith(".html"))) {
          const file = resolve(outDir, name);
          writeFileSync(file, readFileSync(file, "utf8").split(FILES_PLACEHOLDER).join(JSON.stringify(files)));
        }
      },
    } as unknown as OwnedBuildPlugin["closeBundle"],
  };
}
