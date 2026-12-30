/** 🏗️ The Vite build of semio Norms: the play runtime scoped to the standards, rooted here and served at the root of its own host. */
import path from "node:path";
import { fileURLToPath } from "node:url";
import { playViteConfig } from "../../../🎡️play/🏗️builder/🌐️vite/🟦️.ts";
import { defineOwnedBuildConfigFactory } from "../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts";
import { NORMS_SITE_POLICY } from "../../🔨️modules/🔍️site-check/🟦️.ts";
import { normsBuildStampV1, readNormsBuildCatalogV1 } from "./📇️catalog/🟦️.ts";
import { normsBundleMetadataV1 } from "./📇️catalog/📦️metadata.ts";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

function normsSite(projection: ReturnType<typeof readNormsBuildCatalogV1>, rendererSourceDigest?: string) { return playViteConfig(undefined, {
  root,
  scope: process.env.SEMIO_NORMS_SCOPE ?? "standards",
  ...(projection ? { projection: projection.projection } : {}),
  ...(rendererSourceDigest === undefined ? {} : { rendererSourceDigest }),
  html: {
    title: [{ lang: "en", text: "semio Norms" }, { lang: "de", text: "semio Normen" }],
    entry: "./🟦️.ts",
    bodyClass: "h-screen w-screen overflow-hidden bg-background text-foreground",
    loading: { title: [{ lang: "en", text: "Loading semio Norms" }, { lang: "de", text: "semio Normen wird geladen" }] },
    noscript: [{ lang: "en", text: "semio Norms needs JavaScript." }, { lang: "de", text: "semio Normen braucht JavaScript." }],
    cnameHost: NORMS_SITE_POLICY.host,
  },
}); }

export default defineOwnedBuildConfigFactory(async (environment) => {
  const selected = readNormsBuildCatalogV1(process.env.SEMIO_NORMS_CATALOG_INPUT), stamp = normsBuildStampV1(selected, process.env.SEMIO_NORMS_SOURCE_CUT, process.env.SEMIO_NORMS_CATALOG_DIGEST, process.env.SEMIO_NORMS_BROWSER_DIGEST);
  const config = await normsSite(selected, stamp?.sourceCutDigest)(environment), file = process.env.SEMIO_NORMS_MODULES;
  const define = { ...config.define, __SEMIO_NORMS_CATALOG__: JSON.stringify(selected?.projection ?? null), __SEMIO_BUNDLED_PLUGIN_CACHE_VERSION__: JSON.stringify(stamp?.browserOutputsDigest ?? null) };
  if (!file && !stamp) return { ...config, define };
  const record = normsBundleMetadataV1(root, file, stamp);
  return { ...config, define, plugins: [...(config.plugins ?? []), record.main, ...(record.identity ? [record.identity] : [])], worker: { ...config.worker, plugins: () => [record.worker()] } };
});
