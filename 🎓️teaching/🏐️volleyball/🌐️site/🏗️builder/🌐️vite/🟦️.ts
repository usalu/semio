import { viteCacheDirectory } from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/⚡️caching/🌐️vite/📂️paths/🟦️.ts";
import { buildModePolicy, readBuildMode } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
// #region 🔌️Adapters
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { defineOwnedBuildConfigFactory, uiReactBuildPlugin, uiTailwindBuildPlugins, type OwnedBuildPlugin } from "../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts";
import { playgroundStaticSiteBuildOptions, semioViteBuild } from "../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🟦️.ts";
import { semioEmojiIndexHtmlVitePlugin, semioHostHtmlVitePlugin, type SemioHostHtmlSpec } from "../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🌐️site-html/🟦️.ts";
import { semioReferencedAssetsVitePlugin } from "../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🗃️assets/🟦️.ts";
import { semioServeCloseVitePlugin, semioServeUpgradeVitePlugin } from "../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🚦️status-serve/🟦️.ts";
// #endregion 🔌️Adapters
import { compileFigure } from "../../../🔨️modules/🧍️figures/🏗️compile/🟦️.ts";
import { VOLLEYBALL_SITE_HOST } from "../../🚀️deploy/🌐️host.ts";
export { VOLLEYBALL_SITE_HOST } from "../../🚀️deploy/🌐️host.ts";
import { STALE_CHUNK_BOOT_SCRIPT, STALE_CHUNK_ENTRY_ID } from "../../🛟️recovery/🟦️.ts";
import { bundleRoot, repoRoot, siteRoot, volleyballAliases } from "./🔗️aliases.ts";

/** 🧍️ Compiles each lazily imported player at build time or on the dev server. The browser only tessellates geometry and samples the neutral animation channels. */
function volleyballPlayersVitePlugin(): OwnedBuildPlugin {
  const query = "?volleyball-player";
  const prefix = "\0volleyball-player:";
  return {
    name: "volleyball-compiled-players",
    enforce: "pre",
    async resolveId(this: { resolve(id: string, importer?: string, options?: { skipSelf: boolean }): Promise<{ id: string } | null> }, source, importer) {
      if (!source.endsWith(query)) return null;
      const file = await this.resolve(source.slice(0, -query.length), importer, { skipSelf: true });
      return file ? prefix + file.id + ".js" : null;
    },
    async load(this: { addWatchFile(path: string): void }, id) {
      if (!id.startsWith(prefix)) return null;
      const file = id.slice(prefix.length, -3);
      this.addWatchFile(file);
      const source = JSON.parse(await readFile(file, "utf8")) as Pick<Parameters<typeof compileFigure>[0], "asset">;
      const compiled = await compileFigure({ asset: source.asset, mirrored: "all" });
      return `export default JSON.parse(${JSON.stringify(JSON.stringify(compiled))})`;
    },
  };
}

const siteAddress = `https://${VOLLEYBALL_SITE_HOST}/`;

/** 📑️ CDN headers: documents revalidate, hashed assets stay immutable, and frames are refused. */
export const VOLLEYBALL_SITE_HEADERS = [
  "/*",
  "  X-Content-Type-Options: nosniff",
  "  X-Frame-Options: DENY",
  "  Content-Security-Policy: frame-ancestors 'none'",
  "  Referrer-Policy: no-referrer",
  "  Permissions-Policy: camera=(), microphone=(), geolocation=()",
  "/assets/*",
  "  Cache-Control: public, max-age=31536000, immutable",
  "/",
  "  Cache-Control: no-cache",
  "/index.html",
  "  Cache-Control: no-cache",
  "/404.html",
  "  Cache-Control: no-cache",
].join("\n") + "\n";

/** 🛡️ Release Content-Security-Policy: the site's own origin, hashed inline boot code, WebAssembly compilation (never `eval`), workers and blob images for the 3D stage. */
export function volleyballContentSecurityPolicy(html: string): string {
  const hashes = (tag: string): string[] => [...html.matchAll(new RegExp(`<${tag}(?![^>]*\\ssrc=)[^>]*>([\\s\\S]*?)</${tag}>`, "gu"))].map((block) => `'sha256-${createHash("sha256").update(block[1]!).digest("base64")}'`);
  return [
    "default-src 'self'",
    `script-src ${["'self'", "'wasm-unsafe-eval'", ...new Set(hashes("script"))].join(" ")}`,
    `style-src ${["'self'", ...new Set(hashes("style"))].join(" ")}`,
    "style-src-attr 'unsafe-inline'",
    "img-src 'self' data: blob:",
    "font-src 'self'",
    "connect-src 'self'",
    "worker-src 'self' blob:",
    "manifest-src 'self'",
    "object-src 'none'",
    "base-uri 'none'",
    "form-action 'self'",
  ].join("; ");
}

/** 🏐️ The site's name in every language, English first, then German. */
export const VOLLEYBALL_SITE_TITLE = [
  { lang: "en", text: "Volleyball Simulator" },
  { lang: "de", text: "Volleyball-Simulator" },
] as const;

/** 📄️ The site's document before the app runs: it assumes no language. Its title is stated in every language, English first, then German; a reader without scripts is told so in both. The static build names {@link VOLLEYBALL_SITE_HOST}. */
export const volleyballHostDocument: SemioHostHtmlSpec = {
  cnameHost: VOLLEYBALL_SITE_HOST,
  title: [...VOLLEYBALL_SITE_TITLE],
  entry: "./🟦️.ts",
  loading: { title: [...VOLLEYBALL_SITE_TITLE] },
  noscript: [
    { lang: "en", text: "This site needs JavaScript." },
    { lang: "de", text: "Diese Seite braucht JavaScript." },
  ],
};

/** 🖼️ The installable app icon: a ball on the semio ground, one vector for every size; the tab favicon is the semio emblem the host document already carries. */
export const VOLLEYBALL_ICON_SVG = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512"><rect width="512" height="512" rx="96" fill="#001117"/><circle cx="256" cy="256" r="168" fill="#f7f3e3"/><path d="M256 88c-40 56-40 120 0 168s40 112 0 168M88 256c56-40 120-40 168 0s112 40 168 0" fill="none" stroke="#ff344f" stroke-width="22" stroke-linecap="round"/><circle cx="256" cy="256" r="168" fill="none" stroke="#34d1bf" stroke-width="14"/></svg>`;

/** 📱️ The web app manifest: installable, standalone, with a maskable vector icon. */
export const VOLLEYBALL_MANIFEST = {
  name: "Volleyball Simulator",
  lang: "en",
  short_name: "Volleyball",
  start_url: "/",
  scope: "/",
  display: "standalone",
  background_color: "#f7f3e3",
  theme_color: "#f7f3e3",
  icons: [
    { src: "/favicon.svg", type: "image/svg+xml", sizes: "any", purpose: "any" },
    { src: "/icon.svg", type: "image/svg+xml", sizes: "any", purpose: "maskable" },
  ],
} as const;

/** 🪪️ Seals the release document's inline scripts and installs recovery before the generated entry. */
export function volleyballReleaseHtml(html: string): string {
  const head = [
    `<meta name="description" lang="en" content="Learn volleyball in 3D: the 5-1 rotation from every role, serve receive, techniques, rules and beach volleyball." />`,
    `<meta name="description" lang="de" content="Volleyball in 3D lernen: die 5-1-Rotation aus jeder Rolle, Annahme, Techniken, Regeln und Beachvolleyball." />`,
    `<meta name="theme-color" media="(prefers-color-scheme: light)" content="#f7f3e3" />`,
    `<meta name="theme-color" media="(prefers-color-scheme: dark)" content="#001117" />`,
    `<link rel="canonical" href="${siteAddress}" />`,
    `<link rel="manifest" href="/manifest.webmanifest" />`,
    `<link rel="apple-touch-icon" href="/icon.svg" />`,
  ].join("\n    ");
  const described = html.replace("</title>", `</title>\n    ${head}`);
  const tagged = described.replace(/<script(?=\s)(?=[^>]*\stype="module")(?=[^>]*\ssrc=)/u, `<script id="${STALE_CHUNK_ENTRY_ID}"`);
  if (tagged === described) throw new Error("Volleyball release document has no module entry");
  const armed = tagged.replace(/<meta charset="[^"]*" \/>/u, (charset) => `${charset}\n    <script>${STALE_CHUNK_BOOT_SCRIPT}</script>`);
  return armed.replace(/<meta charset="[^"]*" \/>/u, (charset) => `${charset}\n    <meta http-equiv="Content-Security-Policy" content="${volleyballContentSecurityPolicy(armed)}" />`);
}

/** 📦️ Vite: seals the release document and writes crawler, manifest, icon and CDN files. */
function volleyballReleaseDocumentVitePlugin(): OwnedBuildPlugin {
  let outDir = resolve(bundleRoot, "dist");
  let written = true;
  return {
    name: "volleyball-release-document",
    apply: "build",
    enforce: "post",
    transformIndexHtml: { order: "post", handler: volleyballReleaseHtml },
    configResolved(config) {
      outDir = resolve(config.root, config.build.outDir);
      written = config.build.write !== false;
    },
    closeBundle() {
      if (!written) return;
      mkdirSync(outDir, { recursive: true });
      writeFileSync(resolve(outDir, "robots.txt"), `User-agent: *\nAllow: /\nSitemap: ${siteAddress}sitemap.xml\n`);
      writeFileSync(resolve(outDir, "sitemap.xml"), `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><url><loc>${siteAddress}</loc></url></urlset>\n`);
      writeFileSync(resolve(outDir, "_headers"), VOLLEYBALL_SITE_HEADERS);
      writeFileSync(resolve(outDir, "icon.svg"), VOLLEYBALL_ICON_SVG);
      writeFileSync(resolve(outDir, "manifest.webmanifest"), `${JSON.stringify(VOLLEYBALL_MANIFEST, null, 2)}\n`);
    },
  };
}

/** 🎭️ Vite: replaces the Node cast exporter of the staffage library with its browser stand-in, because the library's barrel re-exports it.
 * @see ./🌐️cast-stub.ts — the stand-in */
export function volleyballBrowserCastVitePlugin(): OwnedBuildPlugin {
  return {
    name: "volleyball-browser-cast",
    enforce: "pre",
    resolveId(source: string) {
      return source.replaceAll("\\", "/").endsWith("📤️export/🎭️cast/🟦️.ts") ? resolve(siteRoot, "🏗️builder/🌐️vite/🌐️cast-stub.ts") : null;
    },
  };
}

/** 👀️ Keep macOS hot reload on non-polling Node watchers so dependency watches do not consolidate into recursive FSEvents streams over the shared checkout. */
export function volleyballDevWatchOptions(platform: string, setting: string | undefined) {
  if (setting === "off") return { hmr: false as const, watch: null };
  return platform === "darwin" ? { watch: { useFsEvents: false, usePolling: false } } : {};
}

/** 🏐️ Vite: the volleyball teaching site, a static React and Tailwind bundle without a backend. Assets resolve from the domain root and land in the package's `dist`; a release build is what `https://${VOLLEYBALL_SITE_HOST}` serves. Vite's dependency cache is the one the repository issues for the build mode, and `TEACHING_VOLLEYBALL_WATCH=off` stops the dev server watching the sources.
 * @see ../../🟦️.ts — the entry
 * @see ../../📦️packages/🟦️typescript/📜️script.ts — the `dev-site` and `build` verbs */
export default defineOwnedBuildConfigFactory(({ mode }) => ({
  root: siteRoot,
  base: "/",
  publicDir: false,
  worker: { format: "es" as const, plugins: () => [volleyballBrowserCastVitePlugin()] },
  cacheDir: viteCacheDirectory(repoRoot, { ...process.env, SEMIO_BUILD_MODE: readBuildMode(mode) }),
  plugins: [
    volleyballPlayersVitePlugin(),
    volleyballBrowserCastVitePlugin(),
    semioServeCloseVitePlugin(),
    semioServeUpgradeVitePlugin(),
    ...semioHostHtmlVitePlugin(repoRoot, volleyballHostDocument),
    semioEmojiIndexHtmlVitePlugin(siteRoot),
    ...semioReferencedAssetsVitePlugin(repoRoot),
    ...uiTailwindBuildPlugins(),
    uiReactBuildPlugin(),
    volleyballReleaseDocumentVitePlugin(),
  ],
  build: (() => {
    const built = semioViteBuild(undefined, buildModePolicy(readBuildMode(mode)));
    return playgroundStaticSiteBuildOptions({ ...built, outDir: resolve(bundleRoot, "dist", readBuildMode(mode)) });
  })(),
  define: { "import.meta.vitest": "undefined" },
  server: {
    fs: { allow: [repoRoot] },
    ...volleyballDevWatchOptions(process.platform, process.env.TEACHING_VOLLEYBALL_WATCH),
  },
  resolve: {
    alias: volleyballAliases,
    dedupe: ["react", "react-dom"],
  },
}));
