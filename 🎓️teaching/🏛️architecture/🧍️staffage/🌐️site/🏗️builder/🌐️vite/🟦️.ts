import { viteCacheDirectory } from "../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/⚡️caching/🌐️vite/📂️paths/🟦️.ts";
import { buildModePolicy, readBuildMode } from "../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
// #region 🔌️Adapters
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineOwnedBuildConfigFactory, uiMinifyBuildPlugin, uiNoBrowserExternalBuildPlugin, uiReactBuildPlugin, uiTailwindBuildPlugins, type OwnedBuildPlugin } from "../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts";
import { playgroundStaticSiteBuildOptions, semioViteBuild } from "../../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts";
import { semioEmojiIndexHtmlVitePlugin, semioHostHtmlVitePlugin, type SemioHostHtmlSpec } from "../../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🌐️site-html/🟦️.ts";
import { semioReferencedAssetsVitePlugin } from "../../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🗃️assets/🟦️.ts";
import { semioServeCloseVitePlugin, semioServeUpgradeVitePlugin } from "../../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🚦️status-serve/🟦️.ts";
import { STAFFAGE_MODULE_PREFIXES, staffageAssetVitePlugin } from "../../../🎯️targets/⚛️react/🌐️vite/🟦️.ts";
import { ASSET_DETAIL_MODULE_META, DESKTOP_OVERVIEW_MODULE_META, PHONE_CATALOG_MODULE_META } from "../../../🎯️targets/⚛️react/🔨️modules/⚡️intent-preload/🟦️.ts";
import { staffageStillVitePlugin } from "../../../🎯️targets/⚛️react/🌐️vite/🏞️stills/🟦️.ts";
// #endregion 🔌️Adapters
import { overviewStills } from "./🖼️stills/🟦️.ts";
import { modelHeadHints, modelHeadHintScript } from "./⚡️model-head/🟦️.ts";
import { STAFFAGE_STARTUP_RETRY_MARKUP, STALE_CHUNK_BOOT_SCRIPT, STALE_CHUNK_ENTRY_ID } from "../../🛟️recovery/🟦️.ts";

const siteRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const bundleRoot = resolve(siteRoot, "📦️packages/🟦️typescript");
const repoRoot = resolve(siteRoot, "../../../..");
const staffage = resolve(repoRoot, "🎓️teaching/🏛️architecture/🧍️staffage");

/** 🌍️ The custom domain the static build is published under. Written into `CNAME` at the build root. */
export const STAFFAGE_SITE_HOST = "staffage.semio-tech.com";

/** 📑️ CDN headers: documents revalidate, hashed assets stay immutable, and frames are refused. */
export const STAFFAGE_SITE_HEADERS = [
  "/*",
  "  X-Content-Type-Options: nosniff",
  "  X-Frame-Options: DENY",
  "  Content-Security-Policy: frame-ancestors 'none'",
  "  Referrer-Policy: no-referrer",
  "/assets/*",
  "  Cache-Control: public, max-age=31536000, immutable",
  "/",
  "  Cache-Control: no-cache",
  "/index.html",
  "  Cache-Control: no-cache",
  "/404.html",
  "  Cache-Control: no-cache",
].join("\n") + "\n";

/** 🛡️ Release Content-Security-Policy: the site's own origin, hashed inline boot code, WebAssembly compilation for the DWG encoder (never `eval`), and blob images for exports.
 * @see ../../../🔨️modules/📤️export/🖊️dwg/🟦️.ts — the encoder that instantiates `staffage_dwg.wasm` */
export function staffageContentSecurityPolicy(html: string): string {
  const hashes = (tag: string): string[] => [...html.matchAll(new RegExp(`<${tag}(?![^>]*\\ssrc=)[^>]*>([\\s\\S]*?)</${tag}>`, "gu"))].map((block) => `'sha256-${createHash("sha256").update(block[1]!).digest("base64")}'`);
  return [
    "default-src 'self'",
    `script-src ${["'self'", "'wasm-unsafe-eval'", ...new Set(hashes("script"))].join(" ")}`,
    `style-src ${["'self'", ...new Set(hashes("style"))].join(" ")}`,
    "style-src-attr 'unsafe-inline'",
    "img-src 'self' data: blob:",
    "font-src 'self'",
    "connect-src 'self'",
    "manifest-src 'self'",
    "object-src 'none'",
    "base-uri 'none'",
    "form-action 'self'",
  ].join("; ");
}

/** 📄️ The site's document before the app runs: it assumes no language. Its title is stated in every language, English first, then German; a reader without scripts is told so in both. The static build names {@link STAFFAGE_SITE_HOST}. */
export const staffageHostDocument: SemioHostHtmlSpec = {
  cnameHost: STAFFAGE_SITE_HOST,
  title: [
    { lang: "en", text: "Architectural Staffage Archive" },
    { lang: "de", text: "Archiv architektonischer Staffage" },
  ],
  entry: "./🟦️.ts",
  loading: {
    title: [
      { lang: "en", text: "Architectural Staffage Archive" },
      { lang: "de", text: "Archiv architektonischer Staffage" },
    ],
  },
  noscript: [
    { lang: "en", text: "This site needs JavaScript." },
    { lang: "de", text: "Diese Seite braucht JavaScript." },
  ],
};

/** 🧊️ The modules of the 3D model pipeline: the volume module, the GLB, FBX, model and bundle exporters of the library and the neutral model kernel with its viewer. The archive reaches them only through dynamic imports (the viewer chunk and the lazy exporters), but the library's barrel re-exports them, so a release build declares them free of import-time side effects: Rollup then drops what the entry does not use and the 2D-only path never downloads them. */
export const staffageModelPipeline = (id: string): boolean => /\/(?:🧊volume|📤export\/(?:🧊glb|🎬fbx|🗿model|🗜zip\/📦models)|🧊3d\/🗿model)\//u.test(id.replaceAll("\\", "/").replaceAll("\uFE0F", ""));

const libraryEntry = resolve(staffage, "📦️packages/🟦️typescript/🟦️.ts").replaceAll("\\", "/");
const hasModuleSideEffects = (id: string): boolean => id.replaceAll("\\", "/") !== libraryEntry && !staffageModelPipeline(id);

/** 🗃️ Whether a module is catalog data (a served asset module or a JSON document): a release build leaves chunks made only of it unminified. */
export const staffageDataModule = (id: string): boolean => STAFFAGE_MODULE_PREFIXES.some((prefix) => id.startsWith(prefix)) || id.split("?")[0]!.endsWith(".json");

/** 🪪️ Seals the release document's inline scripts and installs recovery before the generated entry. */
export function staffageReleaseHtml(html: string): string {
  const head = [
    `<meta name="description" lang="en" content="An archive of handcrafted architectural staffage with dimensions, motion and physical models." />`,
    `<meta name="description" lang="de" content="Ein Archiv handgefertigter architektonischer Staffage mit Maßen, Bewegung und physikalischen Modellen." />`,
    `<meta name="theme-color" media="(prefers-color-scheme: light)" content="#f7f3e3" />`,
    `<meta name="theme-color" media="(prefers-color-scheme: dark)" content="#001117" />`,
    `<link rel="manifest" href="/manifest.webmanifest" />`,
  ].join("\n    ");
  const described = html.replace("</title>", `</title>\n    ${head}`)
    .replace(/(<link rel="icon" href=")\.\//gu, "$1/")
    .replace("</body>", `    ${STAFFAGE_STARTUP_RETRY_MARKUP}\n  </body>`);
  const tagged = described.replace(/<script(?=\s)(?=[^>]*\stype="module")(?=[^>]*\ssrc=)/u, `<script id="${STALE_CHUNK_ENTRY_ID}"`);
  if (tagged === described) throw new Error("Staffage release document has no module entry");
  const armed = tagged.replace(/<meta charset="[^"]*" \/>/u, (charset) => `${charset}\n    <script>${STALE_CHUNK_BOOT_SCRIPT}</script>`);
  return armed.replace(/<meta charset="[^"]*" \/>/u, (charset) => `${charset}\n    <meta http-equiv="Content-Security-Policy" content="${staffageContentSecurityPolicy(armed)}" />`);
}

/** 🖼️ Serve overview sheets separately and keep only their placement metadata in the document. */
function firstFrames(): OwnedBuildPlugin {
  let stills: ReturnType<typeof overviewStills> | undefined;
  let outDir = resolve(bundleRoot, "dist");
  let written = true;
  const drawings = () => stills ??= overviewStills(resolve(staffage, "🗂️catalog"));
  return {
    name: "staffage-first-frames",
    configResolved(config) {
      outDir = resolve(config.root, config.build.outDir);
      written = config.build.write !== false;
    },
    configureServer(server) {
      const base = server.config.base.endsWith("/") ? server.config.base : `${server.config.base}/`;
      server.middlewares.use((request, response, next) => {
        const path = request.url?.split("?")[0];
        if (path !== `${base}staffage-overview.svg` && path !== `${base}staffage-overview-phone.svg`) return next();
        response.setHeader("Content-Type", "image/svg+xml; charset=utf-8");
        response.setHeader("Cache-Control", "no-cache");
        response.end(path.endsWith("-phone.svg") ? drawings().phoneSvg : drawings().svg);
      });
      server.watcher.on("change", (file) => { if (file.startsWith(resolve(staffage, "🗂️catalog")) || file.startsWith(resolve(staffage, "🔨️modules"))) stills = undefined; });
    },
    transformIndexHtml(html) {
      const metadata = JSON.stringify(drawings().spans).replaceAll("<", "\\u003c");
      return html.replace('<div id="root">', () => `<script type="application/json" id="staffage-still-spans">${metadata}</script><div id="root">`);
    },
    closeBundle() {
      if (!written) return;
      mkdirSync(outDir, { recursive: true });
      writeFileSync(resolve(outDir, "staffage-overview.svg"), drawings().svg);
      writeFileSync(resolve(outDir, "staffage-overview-phone.svg"), drawings().phoneSvg);
    },
  };
}

/** 📦️ Vite: seals the release document and writes `robots.txt`, `manifest.webmanifest` and `_headers`. */
function staffageReleaseDocumentVitePlugin(): OwnedBuildPlugin {
  let outDir = resolve(bundleRoot, "dist");
  let written = true;
  let indexes: Readonly<Record<string, string>> = {};
  return {
    name: "architecture-staffage-release-document",
    apply: "build",
    enforce: "post",
    generateBundle: {
      order: "pre",
      handler(this: { emitFile(file: { type: "asset"; fileName: string; source: string }): void }, _options, bundle) {
        const { categories } = JSON.parse(readFileSync(resolve(staffage, "🗂️catalog/🔣️.json"), "utf8")) as { categories: { id: string; folder: string }[] };
        const hints = modelHeadHints(categories, Object.values(bundle));
        for (const hint of hints) this.emitFile({ type: "asset", fileName: hint.file, source: hint.source });
        indexes = Object.fromEntries(hints.map(({ category, file }) => [category, "/" + file]));
      },
    },
    transformIndexHtml: {
      order: "post",
      handler(html, context) {
        const chunks = Object.values(context.bundle ?? {});
        const tags = [[ASSET_DETAIL_MODULE_META, "/🔬️detail/🟦️.tsx"], [DESKTOP_OVERVIEW_MODULE_META, "/🏠️overview/🖥️desktop/🟦️.tsx"], [PHONE_CATALOG_MODULE_META, "/🏠️overview/📱️catalog/🟦️.tsx"]].flatMap(([name, suffix]) => {
          const chunk = chunks.find((candidate) => candidate.facadeModuleId?.replaceAll("\\", "/").endsWith(suffix!));
          return chunk === undefined ? [] : [`<meta name="${name}" content="${encodeURI("/" + chunk.fileName)}" />`];
        });
        if (Object.keys(indexes).length > 0) tags.push(`<script>${modelHeadHintScript(indexes)}</script>`);
        return staffageReleaseHtml(tags.length === 0 ? html : html.replace("</title>", `</title>\n    ${tags.join("\n    ")}`));
      },
    },
    configResolved(config) {
      outDir = resolve(config.root, config.build.outDir);
      written = config.build.write !== false;
    },
    closeBundle() {
      if (!written) return;
      mkdirSync(outDir, { recursive: true });
      writeFileSync(resolve(outDir, "robots.txt"), "User-agent: *\nAllow: /\n");
      writeFileSync(resolve(outDir, "_headers"), STAFFAGE_SITE_HEADERS);
      writeFileSync(resolve(outDir, "manifest.webmanifest"), `${JSON.stringify({ name: "Architectural Staffage Archive", lang: "en", short_name: "Staffage", start_url: "/", scope: "/", display: "standalone", background_color: "#f7f3e3", theme_color: "#f7f3e3", icons: [{ src: "/favicon.svg", type: "image/svg+xml", sizes: "any" }] }, null, 2)}\n`);
    },
  };
}

/** 🎭️ Vite: replaces the Node cast exporter with its browser stand-in. The library's barrel re-exports the exporter, so every bundle that reaches the barrel needs it: the page and, apart from it, each worker (Vite bundles a worker with `worker.plugins` alone).
 * @see ./🌐️cast-stub.ts — the stand-in
 * @see ../../../🎯️targets/⚛️react/🔨️modules/🌊️flow/🧵️server/worker.ts — the air flow worker */
export function staffageBrowserCastVitePlugin(): OwnedBuildPlugin {
  return {
    name: "staffage-browser-cast",
    enforce: "pre",
    resolveId(source: string) {
      return source.replaceAll("\\", "/").endsWith("📤️export/🎭️cast/🟦️.ts") ? resolve(siteRoot, "🏗️builder/🌐️vite/🌐️cast-stub.ts") : null;
    },
  };
}

/** 👀️ Keep macOS hot reload on non-polling Node watchers so dependency watches do not consolidate into recursive FSEvents streams over the shared checkout. */
export function staffageDevWatchOptions(platform: string, setting: string | undefined) {
  if (setting === "off") return { hmr: false as const, watch: null };
  return platform === "darwin" ? { watch: { useFsEvents: false, usePolling: false } } : {};
}

/** 🧍️ Vite: the staffage archive site, a static React and Tailwind bundle without a backend. Assets resolve from the domain root and land in the package's `dist`; a release build is what `https://${STAFFAGE_SITE_HOST}` serves. Vite's dependency cache is the one the repository issues for the build mode, and `TEACHING_ARCHITECTURE_STAFFAGE_WATCH=off` stops the dev server watching the sources.
 * @see ../../🟦️.ts — the entry
 * @see ../../📦️packages/🟦️typescript/📜️script.ts — the `dev-site` and `build` verbs */
export default defineOwnedBuildConfigFactory(({ command, mode }) => ({
  root: siteRoot,
  base: "/",
  publicDir: false,
  worker: { format: "es" as const, plugins: () => [staffageBrowserCastVitePlugin(), ...(command === "build" && readBuildMode(mode) === "release" ? [uiNoBrowserExternalBuildPlugin(), uiMinifyBuildPlugin(staffageDataModule)] : [])] },
  cacheDir: viteCacheDirectory(repoRoot, { ...process.env, SEMIO_BUILD_MODE: readBuildMode(mode) }),
  plugins: [
    staffageBrowserCastVitePlugin(),
    staffageAssetVitePlugin(command === "build" && readBuildMode(mode) === "release", command === "build" ? { threads: 1, deferred: true } : {}),
    semioServeCloseVitePlugin(),
    semioServeUpgradeVitePlugin(),
    ...semioHostHtmlVitePlugin(repoRoot, staffageHostDocument),
    semioEmojiIndexHtmlVitePlugin(siteRoot),
    ...semioReferencedAssetsVitePlugin(repoRoot),
    ...uiTailwindBuildPlugins(),
    uiReactBuildPlugin(),
    firstFrames(),
    staffageStillVitePlugin(),
    staffageReleaseDocumentVitePlugin(),
    ...(command === "build" && readBuildMode(mode) === "release" ? [uiNoBrowserExternalBuildPlugin(), uiMinifyBuildPlugin(staffageDataModule)] : []),
  ],
  build: (() => {
    const built = semioViteBuild(undefined, buildModePolicy(readBuildMode(mode)));
    return playgroundStaticSiteBuildOptions({ ...built, ...(built.minify === "esbuild" && { minify: false as const, target: "esnext", cssTarget: built.target }), outDir: resolve(bundleRoot, "dist", readBuildMode(mode)), rollupOptions: { ...built.rollupOptions, maxParallelFileOps: 16, treeshake: built.rollupOptions.treeshake === true ? { moduleSideEffects: hasModuleSideEffects } : built.rollupOptions.treeshake } });
  })(),
  define: { "import.meta.vitest": "undefined" },
  server: {
    fs: { allow: [repoRoot] },
    ...staffageDevWatchOptions(process.platform, process.env.TEACHING_ARCHITECTURE_STAFFAGE_WATCH),
  },
  resolve: {
    alias: [
      { find: /^@teaching\/staffage-react\/app$/, replacement: resolve(staffage, "🎯️targets/⚛️react/📦️packages/🟦️typescript/📚️app/🟦️.tsx") },
      { find: /^@teaching\/staffage-react$/, replacement: resolve(staffage, "🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx") },
      { find: /^@teaching\/staffage$/, replacement: resolve(staffage, "📦️packages/🟦️typescript/🟦️.ts") },
      { find: /^@semio-tech\/ui-react\/introduction$/, replacement: resolve(repoRoot, "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/👋️introduction/🟦️.tsx") },
      { find: /^@semio-tech\/ui-react$/, replacement: resolve(repoRoot, "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx") },
      { find: /^@semio-tech\/ui-react\/i18n$/, replacement: resolve(repoRoot, "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🌐️i18n/🟦️.ts") },
      { find: /^@semio-tech\/ui-react\/chrome$/, replacement: resolve(repoRoot, "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🪟️chrome/🟦️.ts") },
      { find: /^@semio-tech\/framework$/, replacement: resolve(repoRoot, "🧰️framework/📦️packages/🟦️typescript/🟦️.ts") },
    ],
    dedupe: ["react", "react-dom"],
  },
}));
