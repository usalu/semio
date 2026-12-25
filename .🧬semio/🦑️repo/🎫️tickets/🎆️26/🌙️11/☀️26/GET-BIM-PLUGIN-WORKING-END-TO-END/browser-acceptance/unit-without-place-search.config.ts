/** 🧪️ The renderer's Vitest config with the module another team has not landed yet (`🧭️TiledMapHost/🔎️place-search`) replaced by an empty one. */
import { resolve } from "node:path";
import base from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts";

const stub = { find: /^.*🔎️place-search\/🟦️\.ts$/, replacement: resolve(import.meta.dirname, "🗑️generated/place-search-stub.ts") };
export default async (env: unknown) => {
  const config = typeof base === "function" ? await (base as (env: unknown) => unknown)(env) : base;
  const { resolve: resolution = {}, ...rest } = config as { resolve?: { alias?: unknown } };
  const alias = resolution.alias ?? [];
  return { ...rest, resolve: { ...resolution, alias: [stub, ...(Array.isArray(alias) ? alias : Object.entries(alias as object).map(([find, replacement]) => ({ find, replacement })))] } };
};
