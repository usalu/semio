// #region 🧲️Header
// 💻️ .storybook/📖️stories/🧭️coordination/🟦️.ts
// Specs: Single source of truth for the root Storybook's composable scope system.
// Summary: Replaces the hardcoded `ui`/`puzzle`/`framework` stacks in `main.ts` with a data-driven
// registry every consumer derives from: story globs, workspace aliases, watch-ignores, static-dir
// assets (e.g. `/plugin-modules` for OS-shell program boot stories), and lazy scope-gated Vite plugins.
// `STORY_SCOPES` = `HAND_CURATED_SCOPES` (scopes needing aliases/assets/vitePlugins, a cross-owner
// sourceRoot, or living under an area not yet migrated to `📦️packages`) + `GENERATED_SCOPES` (every
// package that opts into Storybook coverage via its own manifest, derived from the repo-lib package
// catalog — see `26/08/06/GENERATED-STORYBOOK-SCOPES-AND-STORIES-FROM-PACKAGE-CATALOG`).
// Pure data + pure functions only — no Vite/Storybook imports (only `node:fs`-backed catalog discovery)
// — so `script.ts` (bun, CLI validation) and the browser runner can import it without dragging in
// the Vite/MDX module graph.
// 2026 Ueli Saluz <ueli@semio-tech.com>
// #endregion 🧲️Header

import { dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { discoverPackages, readSemioMarkerSubTable, loadTaxonomy } from "../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🔍️discovery/🟦️.ts";
import type { AssetDeliveryDeclarationV1 } from "../../../🧰️framework/🔨️modules/🖼️assets/📦️packages/🟦️typescript/🔍️resolver/🧭️dispatch/🟦️.ts";
import { runtimeAssetDeliveries } from "../../../🧰️framework/🔨️modules/🖼️canvas/📦️packages/🟦️typescript/🔌️runtime-assets/🟦️.ts";
import type { OwnedBuildPlugin } from "../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/📜️contract/🟦️.ts";

export type { AssetDeliveryDeclarationV1 };
import {frameworkOsEnginePackageNameV1,frameworkOsEngineSourceOwnersV1} from "../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts";
const RENDERER_WASM_PACKAGES=frameworkOsEngineSourceOwnersV1("renderer").map(frameworkOsEnginePackageNameV1);


/** ⚡️ Prebundle external ports hidden behind excluded workspace package boundaries before the first preview request. */
export const STORYBOOK_PREVIEW_DEPENDENCIES: readonly string[] = [
  "react-dom", "@dnd-kit/core", "@dnd-kit/sortable", "@dnd-kit/utilities",
  "@react-three/fiber", "@xyflow/react", "react-resizable-panels", "pdfjs-dist", "three", "three-mesh-bvh",
  "three/examples/jsm/loaders/GLTFLoader.js", "three/examples/jsm/renderers/SVGRenderer.js",
  "three/addons/loaders/OBJLoader.js", "three/addons/controls/OrbitControls.js",
  "@react-three/drei/web/Select.js",
  ...["Clone", "Edges", "Fbx", "GizmoHelper", "GizmoViewport", "Gltf", "Grid", "Line", "OrbitControls", "OrthographicCamera", "Outlines", "PerspectiveCamera", "Text", "TransformControls", "shapes"].map(name => `@react-three/drei/core/${name}.js`),
];

// #region 🔖️ScopeModel
/** 🗂️ One composable Storybook slice. */
export type StoryScope = {
  readonly id: string;
  readonly wasmPackages?: readonly string[];
  /** 📛️ Emoji-namespaced `meta.title` prefix every owned story must start with. */
  readonly titlePrefix: string;
  /** 🌳️ Repo-root-relative source dirs this scope's stories import from. Watch-ignores are DERIVED: union(all scopes' roots) − union(active scopes' roots). */
  readonly sourceRoots: readonly string[];
  /** 🪞️ Only irregular aliases (css subpaths, single-file entries, wasm pkg entries, `/plugin-modules`-style routes). Regular `@semio-tech/*` aliases are auto-derived from the workspace scan. */
  readonly aliases?: Readonly<Record<string, string>>;
  /** 🎛️ Extra `optimizeDeps.exclude` entries beyond the workspace-package scan. */
  readonly optimizeDepsExclude?: readonly string[];
  /** 🎞️ Static-dir / tile-proxy / mesh-collection assets served via the existing `createAssetBuildPluginsV1` dispatcher. */
  readonly assets?: readonly AssetDeliveryDeclarationV1[];
  /** 🏗️ Lazy scope-gated Vite plugins (only imported when this scope is active). */
  readonly vitePlugins?: () => Promise<OwnedBuildPlugin[]>;
  /**
   * 📚️ Config-relative glob(s) for the scope's feature-owned canonical story leaves.
   */
  readonly storyGlobs?: readonly string[];
};
// #endregion 🔖️ScopeModel

// #region 🔖️ScopeRegistry
const repoRelative = (path: string) => path;

/**
 * 🗂️ Every HAND-CURATED Storybook scope — scopes that cannot (yet) be derived from a package's
 * own opt-in (custom `aliases`/`assets`/`vitePlugins`, a cross-owner `sourceRoots` entry, more than one
 * scope per package, or an owner under an area that hasn't migrated to `📦️packages` yet — `framework`,
 * `infinite`). Add a row here only for those; everything else should
 * prefer the package-catalog opt-in below (`GENERATED_SCOPES`) instead of a new row here — see
 * `26/08/06/GENERATED-STORYBOOK-SCOPES-AND-STORIES-FROM-PACKAGE-CATALOG`.
 */
export const HAND_CURATED_SCOPES: readonly StoryScope[] = [
  {
    id: "ui",
    titlePrefix: "🖱️ui⚛️react",
    sourceRoots: [
      repoRelative("🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript"),
      repoRelative("🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript"),
      repoRelative("🧰️framework/🔨️modules/🖼️assets"),
      repoRelative("🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer"),
    ],
    aliases: {
      "@semio-tech/infinite-canvas-react-renderer": "🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx",
      "@elements/ui/globals.css": "🧰️framework/🔨️modules/🖱️ui/🌐️globals/🎨️.css",
    },
    storyGlobs: [
      "../🧰️framework/🔨️modules/🖱️ui/📖️stories/**/🧪️.story.tsx",
      "../🧰️framework/🔨️modules/🖱️ui/🧱️elements/**/📖️stories/**/🧪️.story.tsx",
    ],
  },
  {
    id: "puzzle",
    wasmPackages: [...RENDERER_WASM_PACKAGES,"@semio-tech/puzzle-wasm"],
    titlePrefix: "🧩️puzzle",
    sourceRoots: [],
    storyGlobs: ["../✏️s/🧑‍💻dev/🧩️puzzle/📖️stories/**/🧪️.story.tsx"],
  },
  {
    id: "puzzle/2d",
    wasmPackages: [...RENDERER_WASM_PACKAGES,"@semio-tech/puzzle-wasm"],
    titlePrefix: "🧩️puzzle🩻️2d",
    sourceRoots: [repoRelative("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d")],
    storyGlobs: ["../✏️s/🧑‍💻dev/🧩️puzzle/📖️stories/🎭️2d-*/🧪️.story.tsx"],
  },
  {
    id: "puzzle/3d",
    wasmPackages: [...RENDERER_WASM_PACKAGES,"@semio-tech/puzzle-wasm"],
    titlePrefix: "🧩️puzzle🧊️3d",
    sourceRoots: [repoRelative("✏️s/🔌️plugins/🧩️puzzle"), repoRelative("🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/📦️packages/🟦️typescript")],
    storyGlobs: ["../✏️s/🧑‍💻dev/🧩️puzzle/📖️stories/🎭️3d-*/🧪️.story.tsx"],
  },
  {
    id: "puzzle/5d",
    wasmPackages: [...RENDERER_WASM_PACKAGES,"@semio-tech/puzzle-wasm"],
    titlePrefix: "🧩️puzzle🕐️5d",
    sourceRoots: [repoRelative("✏️s/🔌️plugins/🧩️puzzle")],
    storyGlobs: ["../✏️s/🧑‍💻dev/🧩️puzzle/📖️stories/🎭️5d-*/🧪️.story.tsx"],
  },
  {
    // 📸️ Hand-curated rather than a package-catalog opt-in (`GENERATED_SCOPES`): the remodel plugin's
    // `📦️packages/🦀️rust/Cargo.toml` is owned by the remodel crate's own worker stream, so the scope is
    // registered here instead of via `[package.metadata.semio.storybook]` the way `block`/`cad`/`animate`
    // declare theirs — 🎫️ 26/09/06/REMODEL-PLUGIN-END-TO-END. Move it to the manifest opt-in once that
    // manifest is free to edit; nothing else here depends on which of the two lists it comes from.
    id: "remodel",
    titlePrefix: "📸️remodel",
    sourceRoots: [repoRelative("✏️s/🧑‍💻dev/📸️remodel")],
    storyGlobs: ["../✏️s/🧑‍💻dev/📸️remodel/📖️stories/**/🧪️.story.tsx"],
  },
  {
    id: "framework",
    wasmPackages: [...RENDERER_WASM_PACKAGES,"@semio-tech/flow-core"],
    titlePrefix: "🛠️framework",
    sourceRoots: [repoRelative("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript"), repoRelative("🧰️framework/📦️packages/🟦️typescript")],
    storyGlobs: [
      "../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/**/📖️stories/**/🧪️.story.tsx",
      "../✏️s/🧑‍💻dev/📖️stories/**/🧪️.story.tsx",
    ],
  },
  {
    id: "framework/hosts",
    wasmPackages: [...RENDERER_WASM_PACKAGES,"@semio-tech/flow-core"],
    titlePrefix: "🛠️framework🔌️hosts",
    sourceRoots: [
      repoRelative("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript"),
      repoRelative("🧰️framework/📦️packages/🟦️typescript"),
      repoRelative("🧰️framework/🔨️modules/🗺️surface"),
      repoRelative("🧰️framework/🔨️modules/✍️editor"),
      repoRelative("🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🎁️browser-package/📦️packages/🦀️rust"),
    ],
    aliases: {
      "@semio-tech/framework-renderer-react": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx",
    },
    storyGlobs: ["../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/**/📖️stories/**/🧪️.story.tsx"],
  },
  {
    id: "framework/os",
    wasmPackages: [...RENDERER_WASM_PACKAGES,"@semio-tech/flow-core"],
    titlePrefix: "🛠️framework🖥️os",
    sourceRoots: [
      repoRelative("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript"),
      repoRelative("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🦀️rust"),
      repoRelative("🧰️framework/📦️packages/🟦️typescript"),
      repoRelative("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry"),
      repoRelative("🧰️framework/🛍️products/💻️os"),
    ],
    aliases: {
      "@semio-tech/framework-renderer-react": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx",
      "@semio-tech/framework-renderer-wgpu": "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎬️renderer-boot/🟦️.ts",
      "/plugin-modules": "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript/dist/dev/🔌️plugin-modules",
      "/renderer-modules": ".🧬semio/🦑️repo/⚡️cache/📺️renderer-modules",
    },
    assets: [
      { kind: "static-dir", route: "/plugin-modules", root: "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript/dist/dev/🔌️plugin-modules" },
      ...runtimeAssetDeliveries(),
      { kind: "static-dir", route: "/renderer-modules", root: ".🧬semio/🦑️repo/⚡️cache/📺️renderer-modules" },
    ],
    vitePlugins: async () => {
      const { playgroundIframeEmbedHeadersPlugin } = await import(/* @vite-ignore */ "../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript/🌐️iframe/🟦️.ts");
      return [playgroundIframeEmbedHeadersPlugin()];
    },
    storyGlobs: ["../✏️s/🧑‍💻dev/📖️stories/**/🧪️.story.tsx"],
  },
  {
    id: "infinite",
    titlePrefix: "♾️infinite",
    sourceRoots: [
      repoRelative("🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer"),
      repoRelative("🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/📦️packages/🟦️typescript"),
      repoRelative("🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🖼️assets"),
    ],
    aliases: {
      "@semio-tech/infinite-canvas-react-renderer": "🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/🟦️.tsx",
    },
    storyGlobs: ["../🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/📖️stories/**/🧪️.story.tsx"],
  }
];
// #endregion 🔖️ScopeRegistry

// #region 🔖️GeneratedScopes
/**
 * 🏷️ Opt-in Storybook coverage a package declares in its OWN manifest — rust
 * `[package.metadata.semio.storybook]`, TS `package.json`'s `"semio": {"storybook": {...}}` (read via
 * `readSemioMarkerSubTable`, the generic per-package opt-in mechanism in the shared repo-lib discovery
 * module). `sourceRoots`/`storyGlobs` entries are OWNER-relative (joined against the discovered
 * package's `ownerRel`; `"."` denotes the owner root itself) so a scope survives its owning package's
 * directory moving without a manifest edit — only `📦️packages/…`'s own manifest and this generator need
 * updating, never a literal full path here. Deliberately minimal (id/titlePrefix/sourceRoots/storyGlobs
 * only, one scope per package, no `aliases`/`assets`/`vitePlugins`) — a package needing more than this
 * stays a `HAND_CURATED_SCOPES` entry instead. See
 * `26/08/06/GENERATED-STORYBOOK-SCOPES-AND-STORIES-FROM-PACKAGE-CATALOG`.
 */
type StorybookOptIn = {
  readonly wasmPackages?: readonly string[];
  readonly id?: string;
  readonly titlePrefix?: string;
  readonly sourceRoots?: readonly string[];
  readonly storyGlobs?: readonly string[];
};

/** 🧹️ Narrows the untyped `Record<string, unknown>` `readSemioMarkerSubTable` returns down to the fields `StorybookOptIn` actually understands, dropping anything else silently (a package's opt-in table is its own manifest's business — this generator only reads what it needs). */
function coerceStorybookOptIn(raw: Record<string, unknown> | undefined): StorybookOptIn | undefined {
  if (!raw) return undefined;
  if(raw.wasmPackages!==undefined&&(!Array.isArray(raw.wasmPackages)||raw.wasmPackages.some(value=>typeof value!=="string")))throw Error("Explicit Storybook WASM package requirements required");
  const strings = (value: unknown): readonly string[] | undefined => (Array.isArray(value) ? value.filter((v): v is string => typeof v === "string") : undefined);
  return {
    wasmPackages: strings(raw.wasmPackages),
    id: typeof raw.id === "string" ? raw.id : undefined,
    titlePrefix: typeof raw.titlePrefix === "string" ? raw.titlePrefix : undefined,
    sourceRoots: strings(raw.sourceRoots),
    storyGlobs: strings(raw.storyGlobs),
  };
}

/** 📖️ Every package-catalog-derived scope: walks `discoverPackages(repoRoot)`, keeps only packages whose manifest opts into `storybook`, and resolves each declared owner-relative `sourceRoots`/`storyGlobs` entry against that package's real, freshly-discovered `ownerRel` — never a literal path baked in here. */
export function buildGeneratedScopes(repoRoot: string): readonly StoryScope[] {
  const taxonomy = loadTaxonomy();
  const scopes: StoryScope[] = [];
  for (const pkg of discoverPackages(repoRoot, taxonomy)) {
    const optIn = coerceStorybookOptIn(readSemioMarkerSubTable(join(repoRoot, pkg.manifestPath), pkg.lang, "storybook", taxonomy));
    if (!optIn) continue;
    if (!optIn.sourceRoots || optIn.sourceRoots.length === 0) {
      throw new Error(`[storybook] "${pkg.manifestPath}" opts into Storybook coverage but declares no sourceRoots.`);
    }
    const id = optIn.id ?? pkg.id;
    scopes.push({
      id,
      titlePrefix: optIn.titlePrefix ?? id,
      wasmPackages: optIn.wasmPackages,
      sourceRoots: optIn.sourceRoots.map((root) => join(pkg.ownerRel, root).replaceAll("\\", "/")),
      ...(optIn.storyGlobs ? { storyGlobs: optIn.storyGlobs.map((glob) => `../${join(pkg.ownerRel, glob).replaceAll("\\", "/")}`) } : {}),
    });
  }
  return scopes;
}

const HERE = dirname(fileURLToPath(import.meta.url));

/** 🏠️ Resolves the repository root from the Storybook story-coordination owner. */
export function repoRootFromHere(): string {
  return resolve(HERE, "../../..");
}

/** 🗂️ Every package-catalog-derived scope, resolved against the real on-disk repo root. */
export const GENERATED_SCOPES: readonly StoryScope[] = buildGeneratedScopes(repoRootFromHere());
// #endregion 🔖️GeneratedScopes

// #region 🔖️ScopeMerge
/** 🗂️ Every registered Storybook scope: `HAND_CURATED_SCOPES` plus every package-catalog opt-in (`GENERATED_SCOPES`). Throws on an id collision (config-time conflict, never silent last-wins — same discipline as `buildScopeAliases`). */
export const STORY_SCOPES: readonly StoryScope[] = (() => {
  const merged: StoryScope[] = [...HAND_CURATED_SCOPES];
  const seenIds = new Set(merged.map((s) => s.id));
  for (const scope of GENERATED_SCOPES) {
    if (seenIds.has(scope.id)) throw new Error(`[storybook] generated scope id ${JSON.stringify(scope.id)} collides with a HAND_CURATED_SCOPES entry — rename one.`);
    seenIds.add(scope.id);
    merged.push(scope);
  }
  return merged;
})();
// #endregion 🔖️ScopeMerge

// #region 🔖️ScopeResolution
/** 🎯️ A scope token matches a registered scope's id or any of its descendants (`puzzle` matches `puzzle/2d`). */
function scopeTokenMatches(token: string, scopeId: string): boolean {
  return scopeId === token || scopeId.startsWith(`${token}/`);
}

/** 🧵️ Parses `STORYBOOK_SCOPE` (comma-separated scope ids/prefixes) into the active `StoryScope[]`. Empty → every scope. Throws listing registered ids on an unknown token. */
export function resolveActiveScopes(expr: string): StoryScope[] {
  const tokens = expr
    .split(",")
    .map((t) => t.trim())
    .filter(Boolean);
  if (tokens.length === 0) return [...STORY_SCOPES];
  const known = new Set(STORY_SCOPES.map((s) => s.id));
  for (const token of tokens) {
    if (!STORY_SCOPES.some((s) => scopeTokenMatches(token, s.id))) {
      throw new Error(`[storybook] unknown scope ${JSON.stringify(token)}. Registered scopes: ${Array.from(known).join(", ")}`);
    }
  }
  return STORY_SCOPES.filter((s) => tokens.some((token) => scopeTokenMatches(token, s.id)));
}

/** 📖️ One or more story globs per active scope; parent scopes provide the complete owned population. */
export function buildScopeStoryGlobs(activeScopes: readonly StoryScope[]): string[] {
  const ids = activeScopes.map((s) => s.id);
  const topLevel = activeScopes.filter((s) => !ids.some((other) => other !== s.id && scopeTokenMatches(other, s.id)));
  return topLevel.flatMap((s) => s.storyGlobs ?? []);
}

/** 🔗️ Merges auto-derived workspace aliases with each active scope's irregular `aliases`. Throws on a key registered with two different values (config-time conflict, not silent last-wins). */
export function buildScopeAliases(activeScopes: readonly StoryScope[], workspaceAliases: Readonly<Record<string, string>>): Record<string, string> {
  const alias: Record<string, string> = { ...workspaceAliases };
  for (const scope of activeScopes) {
    for (const [key, value] of Object.entries(scope.aliases ?? {})) {
      if (alias[key] !== undefined && alias[key] !== value) {
        throw new Error(`[storybook] alias conflict for ${JSON.stringify(key)}: ${JSON.stringify(alias[key])} (workspace/earlier scope) vs ${JSON.stringify(value)} (scope ${JSON.stringify(scope.id)})`);
      }
      alias[key] = value;
    }
  }
  return alias;
}

/** 📐️ Vite alias entries in which every record key matches its whole specifier: `@semio-tech/x` never rewrites `@semio-tech/x/sub`, so subpaths keep resolving through the package's own `exports`. A plain string `find` substitutes by prefix and turns `@semio-tech/x/sub` into `<replacement>/sub`. `existing` (an array or a record, as Vite and Storybook leave it) follows the exact entries. */
export function buildExactAliasEntries(record: Readonly<Record<string, string>>, existing?: unknown): Array<{ readonly find: string | RegExp; readonly replacement: string }> {
  const exact = Object.entries(record).map(([key, replacement]) => ({ find: new RegExp(`^${key.replace(/[.*+?^${}()|[\]\\/]/gu, "\\$&")}$`, "u"), replacement }));
  const kept = Array.isArray(existing) ? existing : Object.entries((existing ?? {}) as Record<string, string>).map(([find, replacement]) => ({ find, replacement }));
  return [...exact, ...kept];
}

/** 👁️ Watch-ignore inversion: ignore every source root NOT owned by an active scope, so adding a scope automatically shrinks/grows everyone's ignore set correctly. */
export function buildScopeWatchIgnores(activeScopes: readonly StoryScope[]): string[] {
  const activeRoots = new Set(activeScopes.flatMap((s) => s.sourceRoots));
  const allRoots = new Set(STORY_SCOPES.flatMap((s) => s.sourceRoots));
  const inactiveRoots = Array.from(allRoots).filter((root) => !activeRoots.has(root));
  return inactiveRoots.map((root) => `**/${root}/**`);
}

/** 🎯️ True when `prefix` is (a prefix of) an active scope id — used by `preview.tsx` to gate scope-specific behavior via `__STORYBOOK_ACTIVE_SCOPES__`. */
export function scopeActive(activeScopeIds: readonly string[], prefix: string): boolean {
  return activeScopeIds.some((id) => scopeTokenMatches(prefix, id));
}
/** 🎯️ The absolute directories the dev watcher may enter: the `.storybook` folder, every active scope's source roots, the directory each story glob starts in (globs are relative to `.storybook`) and the directory of each extra alias target. Everything else below the repository root stays unwatched, because a watcher crawl of the whole repository pinned a core and grew past 3 GB without serving one request. */
export function buildScopeWatchRoots(activeScopes: readonly StoryScope[], repoRoot: string, extraTargets: readonly string[] = []): string[] {
  const storybookDir = resolve(repoRoot, ".storybook");
  const globBase = (glob: string): string => {
    const segments = glob.split("/"), literal = segments.slice(0, Math.max(0, segments.findIndex((part) => /[*?{}[\]]/u.test(part))));
    return resolve(storybookDir, ...(literal.length ? literal : segments));
  };
  const roots = [storybookDir, ...activeScopes.flatMap((scope) => [...scope.sourceRoots.map((root) => resolve(repoRoot, root)), ...(scope.storyGlobs ?? []).map(globBase)]), ...extraTargets.map((target) => dirname(resolve(repoRoot, target))).filter((directory) => { const inside = relative(repoRoot, directory); return !inside.startsWith("..") && inside.split(sep).length >= 3; })];
  return Array.from(new Set(roots)).sort();
}

/** 🔎️ True when `path` is inside a watched root or is an ancestor the watcher must pass through to reach one. */
export function isWatchedPathV1(path: string, roots: readonly string[]): boolean {
  const normal = resolve(path);
  return roots.some((root) => normal === root || normal.startsWith(root + sep) || root.startsWith(normal + sep));
}
/** 🧱️ Keeps Storybook's global initializer ahead of chunks consuming its external module bindings. */
export function storybookRuntimeChunk(id: string): string | undefined {
  return id.replaceAll("\\", "/").endsWith("/storybook/dist/preview/runtime.js") ? "storybook-runtime" : undefined;
}
// #endregion 🔖️ScopeResolution
