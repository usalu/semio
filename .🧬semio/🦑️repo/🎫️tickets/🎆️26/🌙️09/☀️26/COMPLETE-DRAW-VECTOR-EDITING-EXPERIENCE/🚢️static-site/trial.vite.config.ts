/** 🧪️ Trial wrapper of the draw variant config: cut sources only, the flow engine stubbed. */
import { existsSync } from "node:fs";
import base from "./✏️s/🧑‍💻dev/🎭️variants/🖍️draw/🏗️builder/🌐️vite/🟦️.ts";

const clone = import.meta.dirname ?? process.cwd();
const live = "/Users/ueli/Documents/semio/";
const trial = {
  name: "trial",
  enforce: "pre" as const,
  async resolveId(this: any, source: string, importer: string | undefined, options: any) {
    const resolved = await this.resolve(source, importer, { ...options, skipSelf: true });
    if (resolved && resolved.id.startsWith(live) && !resolved.id.includes("/.cache/")) return { ...resolved, id: clone + "/" + resolved.id.slice(live.length) };
    return resolved;
  },
  load(id: string) {
    if (/\/prototype\/flow\//.test(id) && !existsSync(id.split("?")[0]!)) return "export default async () => { throw new Error('the flow engine is not part of this trial'); };";
    return null;
  },
};

export default async (...args: unknown[]) => {
  const config = await (base as any)(...args);
  return { ...config, plugins: [trial, ...(config.plugins ?? [])], worker: { ...config.worker, rollupOptions: undefined }, build: { ...config.build, sourcemap: false, outDir: clone + "/trial-dist", emptyOutDir: true, rollupOptions: { ...config.build?.rollupOptions, output: undefined } } };
};
