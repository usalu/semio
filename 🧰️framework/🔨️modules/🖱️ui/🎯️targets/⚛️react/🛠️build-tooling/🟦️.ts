//#region 🔌️Adapters
import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";
import { isBuiltin } from "node:module";
import { transformWithEsbuild, type Plugin } from "vite";
//#endregion 🔌️Adapters

import type { OwnedBuildConfig, OwnedBuildConfigFactory, OwnedBuildPlugin } from "../📦️packages/🟦️typescript/🛠️build-tooling/📜️contract/🟦️.ts";
export type * from "../📦️packages/🟦️typescript/🛠️build-tooling/📜️contract/🟦️.ts";

//#region 🏭️Factories
/** 🎨️ Tailwind's temporary build adapter behind the UI package that declares it. Tailwind scans `**\/*` below the Vite root for every stylesheet that carries `@import "tailwindcss"` without `source(none)`; `sourceBase` narrows exactly that automatic scan to one directory (explicit `@source` lines stay untouched), which a host whose Vite root is the whole repository needs, because the repository-wide walk never finishes. */
export function uiTailwindBuildPlugins(options: Readonly<{ sourceBase?: string }> = {}): OwnedBuildPlugin[] {
  const plugins = tailwindcss() as unknown as OwnedBuildPlugin[], { sourceBase } = options;
  if (sourceBase === undefined) return plugins;
  return plugins.map((plugin) => {
    const resolved = (plugin as { configResolved?: unknown }).configResolved;
    if (typeof resolved !== "function") return plugin;
    return { ...plugin, configResolved: function (this: unknown, config: object) { return (resolved as (config: object) => unknown).call(this, Object.create(config, { root: { value: sourceBase } })); } } as unknown as OwnedBuildPlugin;
  });
}

/** 🪞️ The packages that must resolve to exactly one physical copy in every React host bundle, so a cross-scope import can never mount a second React and break hooks. */
export const UI_REACT_SINGLETON_PACKAGES: readonly string[] = ["react", "react-dom"];

/** ⚛️ React's temporary build adapter behind the UI package that declares it, plus the dedupe of {@link UI_REACT_SINGLETON_PACKAGES} that no host config may forget. */
export function uiReactBuildPlugin(): OwnedBuildPlugin[] {
  const singleton: OwnedBuildPlugin = { name: "semio:react-singleton", config: () => ({ resolve: { dedupe: UI_REACT_SINGLETON_PACKAGES } }) };
  return [...(react() as unknown as OwnedBuildPlugin[]), singleton];
}

/** 🗜️ Minifies the chunks of a release build a few at a time and leaves the chunks whose modules all satisfy `isData` as they are: megabytes of string literals gain nothing from a minifier, which would copy each of them through the compiler while every chunk of the build waits in memory. Set `build.minify` to `false` so this plugin is the only minifier.
 * @param concurrency how many chunks are minified at once */
export function uiMinifyBuildPlugin(isData: (moduleId: string) => boolean, concurrency = 2): OwnedBuildPlugin {
  const waiting: (() => void)[] = [];
  let running = 0;
  return {
    name: "semio:minify-code-chunks",
    apply: "build",
    async renderChunk(code, chunk) {
      if (Object.keys(chunk.modules).every(isData)) return null;
      if (running >= concurrency) await new Promise<void>((resume) => waiting.push(resume));
      running++;
      try {
        const { code: minified } = await transformWithEsbuild(code, chunk.fileName, { minify: true, treeShaking: true, format: "esm", charset: "utf8", target: "es2022", sourcemap: false });
        return { code: minified, map: null };
      } finally {
        running--;
        waiting.shift()?.();
      }
    },
  };
}

/** 🚫️ Fails a build at its end when browser code reaches a Node built-in module: Vite answers such an import with an empty stand-in and a warning, and the page throws when it first uses the stand-in. The failure names every module with the file that imports it, one `  <module> imported by <file>` line each, also when Rollup stops first at a named import the stand-in lacks (the original error is the cause).
 * @see https://vite.dev/guide/troubleshooting.html#module-externalized-for-browser-compatibility */
export function uiNoBrowserExternalBuildPlugin(): OwnedBuildPlugin {
  const reached = new Map<string, { readonly module: string; readonly importer: string }>();
  return {
    name: "semio:no-browser-external",
    enforce: "pre",
    apply: "build",
    async resolveId(id, importer) {
      if (importer === undefined || !isBuiltin(id)) return null;
      const resolved = await this.resolve(id, importer, { skipSelf: true });
      if (resolved?.id.startsWith("__vite-browser-external") === true) reached.set(`${id}\0${importer}`, { module: id, importer: importer.split("?")[0]! });
      return null;
    },
    buildEnd(error) {
      if (reached.size === 0) return;
      const lines = [...reached.values()].sort((left, right) => left.module.localeCompare(right.module) || left.importer.localeCompare(right.importer)).map(({ module, importer }) => `  ${module} imported by ${importer}`);
      throw new Error(`Browser code reaches Node built-in modules:\n${lines.join("\n")}`, error === undefined ? undefined : { cause: error });
    },
  };
}

/** 🧪️ Defines a test/build config without exporting Vitest or Vite types. */
export function defineOwnedTestConfig<T extends OwnedBuildConfig>(config: T): T {
  return defineConfig(config as never) as T;
}

/** 🏗️ Identity helper for owned build configs that need no implementation runtime. */
export function defineOwnedBuildConfig<T extends OwnedBuildConfig>(config: T): T {
  return config;
}

/** 🏭️ Identity helper for an owned build config a build tool resolves per command, the form a
 * configuration whose shape depends on `serve` versus `build` must take. */
export function defineOwnedBuildConfigFactory<T extends OwnedBuildConfigFactory>(factory: T): T {
  return factory;
}
//#endregion 🏭️Factories

//#region 🧭️HostAdmission
const HOST_PLUGIN_DATA_MEMBERS: ReadonlySet<string> = new Set(["name", "enforce", "apply"]);

/** 🧭️ Whether an owned plugin has the shape Vite's plugin host reads: a name, and every other member is either data the host defines (`enforce`, `apply`) or a hook function (any hook may also be a `{ handler }` object, the form Tailwind's `transform` takes). */
function hasHostPluginShape(plugin: OwnedBuildPlugin): plugin is OwnedBuildPlugin & Plugin {
  if (typeof plugin.name !== "string" || plugin.name === "") return false;
  return Object.entries(plugin).every(([member, value]) => HOST_PLUGIN_DATA_MEMBERS.has(member) || typeof value === "function" || (typeof value === "object" && value !== null && "handler" in value && typeof value.handler === "function"));
}

/** 🚪️ Hands owned plugins to a Vite plugin list. The plugins are checked at run time against the shape the host reads, so the admission is a narrowing, not an unchecked cast; a plugin that does not fit is refused with its name. */
export function hostBuildPlugins(plugins: readonly OwnedBuildPlugin[]): (OwnedBuildPlugin & Plugin)[] {
  return plugins.map((plugin) => {
    if (!hasHostPluginShape(plugin)) throw new Error(`Owned build plugin ${JSON.stringify(plugin.name)} does not have the shape the Vite plugin host reads`);
    return plugin;
  });
}
//#endregion 🧭️HostAdmission
