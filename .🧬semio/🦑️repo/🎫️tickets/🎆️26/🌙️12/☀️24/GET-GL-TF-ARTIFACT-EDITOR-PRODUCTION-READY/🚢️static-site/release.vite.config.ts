/** 🚢️ The stdio-gltf variant built from a source snapshot: every import stays in the snapshot, the flow engine is stubbed when the products lack it. */
import { existsSync } from "node:fs";
import base from "./✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf/🏗️builder/🌐️vite/🟦️.ts";

const snapshot = import.meta.dirname ?? process.cwd();
const live = process.env.SEMIO_RELEASE_LIVE + "/";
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
    if (resolved && resolved.id.startsWith(live) && !resolved.id.includes("/.cache/")) return { ...resolved, id: snapshot + "/" + resolved.id.slice(live.length) };
    return resolved;
  },
  load(id: string) {
    if (/\/(prototype|release)\/flow\//.test(id) && !existsSync(id.split("?")[0]!)) return "export default async () => { throw new Error('the flow engine is not part of this release'); };";
    return null;
  },
};

export default async (...args: unknown[]) => {
  const config = await (base as any)(...args);
  return { ...config, plugins: [contained, published, ...(config.plugins ?? [])], define: { ...config.define, "import.meta.env.VITE_S_SYNC_TAB": JSON.stringify("hidden"), "import.meta.env.VITE_S_STATIC_SITE": JSON.stringify("1") }, worker: { ...config.worker, rollupOptions: undefined }, build: { ...config.build, sourcemap: false, minify: "esbuild", cssMinify: true, outDir: snapshot + "/release-dist", emptyOutDir: true, rollupOptions: { ...config.build?.rollupOptions, treeshake: true, output: undefined } } };
};
