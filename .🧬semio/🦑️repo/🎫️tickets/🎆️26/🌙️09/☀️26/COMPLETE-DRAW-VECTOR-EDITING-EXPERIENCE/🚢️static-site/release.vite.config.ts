/** 🚢️ The draw variant built from a source snapshot: every import stays in the snapshot, the flow engine is stubbed when the products lack it. */
import { appendFileSync, existsSync } from "node:fs";
import base from "./✏️s/🧑‍💻dev/🎭️variants/🖍️draw/🏗️builder/🌐️vite/🟦️.ts";

const snapshot = import.meta.dirname ?? process.cwd();
const origins = [...new Set([process.env.SEMIO_RELEASE_SOURCE, process.env.SEMIO_RELEASE_LIVE])].filter(Boolean).map(folder => folder + "/");
/** 🧽️ A static site has no hub and no developer servers: the variant catalogue ships without their addresses and data folders. */
const published = {
  name: "release-catalogue",
  enforce: "pre" as const,
  transform(code: string, id: string) {
    if (!id.endsWith("/🎮️playgrounds/🟦️.ts")) return null;
    return { code: code.replace(/ (?:hub|dataDir|userDataDir): "[^"]*",/g, ""), map: null };
  },
};
const contained = {
  name: "release-snapshot",
  enforce: "pre" as const,
  async resolveId(this: any, source: string, importer: string | undefined, options: any) {
    const resolved = await this.resolve(source, importer, { ...options, skipSelf: true });
    const origin = resolved && !resolved.id.startsWith(snapshot + "/") ? origins.find(folder => resolved.id.startsWith(folder) && !resolved.id.slice(folder.length).includes(".cache/")) : undefined;
    if (origin) return { ...resolved, id: snapshot + "/" + resolved.id.slice(origin.length) };
    return resolved;
  },
  load(id: string) {
    if (/\/(prototype|release)\/flow\//.test(id) && !existsSync(id.split("?")[0]!)) return "export default async () => { throw new Error('the flow engine is not part of this release'); };";
    return null;
  },
};

/** 📇️ Every module that goes into an emitted file, of the page and of each worker: the licence notices are checked against this list. */
const listed = {
  name: "release-modules",
  generateBundle(_options: unknown, bundle: Record<string, { type: string; moduleIds?: string[]; originalFileNames?: string[] }>) {
    const ids = Object.values(bundle).flatMap(file => (file.type === "chunk" ? file.moduleIds : file.originalFileNames) ?? []);
    appendFileSync(snapshot + "/release-modules.txt", ids.map(id => id.replaceAll("\0", "").split("?")[0] + "\n").join(""));
  },
};

export default async (...args: unknown[]) => {
  const config = await (base as any)(...args);
  return { ...config, envDir: snapshot + "/.release-env", plugins: [contained, published, listed, ...(config.plugins ?? [])], define: { ...config.define, "import.meta.env.VITE_S_STATIC_SITE": JSON.stringify("1"), "import.meta.env.VITE_S_OPENING_FAULT": JSON.stringify("") }, worker: { ...config.worker, plugins: () => [listed, ...[config.worker?.plugins?.() ?? []].flat()], rollupOptions: undefined }, build: { ...config.build, sourcemap: false, minify: "esbuild", cssMinify: true, outDir: snapshot + "/release-dist", emptyOutDir: true, rollupOptions: { ...config.build?.rollupOptions, treeshake: true, output: undefined } } };
};
