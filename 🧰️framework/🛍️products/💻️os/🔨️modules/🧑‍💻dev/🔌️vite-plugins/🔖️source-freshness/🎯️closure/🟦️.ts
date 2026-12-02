/** 🎯️ The served app's source closure: which filesystem events may reach Vite's file-change pipeline. */
import { existsSync, readFileSync } from "node:fs";
import { basename, dirname, isAbsolute, join, normalize, resolve } from "node:path";

/** 🔭️ What the closure knows about the transformed module set; implemented by the freshness registry. */
export type ClosureViewV1 = { readonly tracks: (file: string) => boolean; readonly tracksDirectory: (directory: string) => boolean; readonly trackedDirectories: () => readonly string[] };

/** 🌍️ The filesystem the closure reads tsconfig files through. */
export type ClosureWorldV1 = { readonly exists: (path: string) => boolean; readonly read: (path: string) => string | undefined };

const nodeWorld: ClosureWorldV1 = { exists: existsSync, read: (path) => { try { return readFileSync(path, "utf8"); } catch { return undefined; } } };

/** 🏷️ True for every file name a TypeScript or JavaScript project configuration can carry. */
export const isProjectConfigurationFileV1 = (file: string): boolean => /^[jt]sconfig(?:\..+)?\.json$/u.test(basename(file));

/** 🧽️ Parses tsconfig text (comments and trailing commas allowed) without any runtime dependency; `undefined` for broken text. */
export function parseProjectConfigurationV1(text: string): unknown {
  let out = "", index = 0, quoted = false;
  while (index < text.length) {
    const char = text[index]!, next = text[index + 1];
    if (quoted) { out += char; if (char === "\\") out += text[++index] ?? ""; else if (char === "\"") quoted = false; index++; continue; }
    if (char === "\"") { quoted = true; out += char; index++; continue; }
    if (char === "/" && next === "/") { while (index < text.length && text[index] !== "\n") index++; continue; }
    if (char === "/" && next === "*") { const end = text.indexOf("*/", index + 2); index = end < 0 ? text.length : end + 2; continue; }
    out += char; index++;
  }
  try { return JSON.parse(out.replace(/,(\s*[}\]])/gu, "$1")); } catch { return undefined; }
}

/** 📦️ Resolves a package-name `extends` the way TypeScript does: walk `node_modules` upward from the tsconfig's directory and try `<name>`, `<name>.json` and `<name>/tsconfig.json`. */
export function resolvePackageConfigurationV1(directory: string, specifier: string, world: ClosureWorldV1 = nodeWorld): string | undefined {
  for (let current = normalize(directory); ; current = dirname(current)) {
    const base = join(current, "node_modules", specifier);
    for (const candidate of [base.endsWith(".json") ? base : `${base}.json`, join(base, "tsconfig.json"), base]) if (candidate.endsWith(".json") && world.exists(candidate)) return candidate;
    if (dirname(current) === current) return undefined;
  }
}

/** 🔗️ The configuration files one tsconfig pulls in: `extends` entries (relative, absolute or package names) and `references`. */
export function projectConfigurationLinksV1(file: string, text: string, world: ClosureWorldV1 = nodeWorld): readonly string[] {
  const parsed = parseProjectConfigurationV1(text) as { extends?: string | string[]; references?: { path?: string }[] } | undefined;
  if (parsed === undefined || parsed === null || typeof parsed !== "object") return [];
  const directory = dirname(file);
  const extended = [parsed.extends ?? []].flat().filter((entry): entry is string => typeof entry === "string").map((entry) => entry.startsWith(".") || isAbsolute(entry) ? resolve(directory, entry.endsWith(".json") ? entry : `${entry}.json`) : resolvePackageConfigurationV1(directory, entry, world) ?? "");
  const referenced = (Array.isArray(parsed.references) ? parsed.references : []).flatMap((entry) => typeof entry?.path === "string" ? [resolve(directory, entry.path)] : []).map((path) => path.endsWith(".json") ? path : join(path, "tsconfig.json"));
  return [...extended, ...referenced].filter((path) => path !== "" && world.exists(path));
}

/** 🧭️ The tsconfig that governs one directory the way tsconfck (Vite's resolver) finds it: the nearest `tsconfig.json` upward. */
export function governingProjectConfigurationV1(directory: string, world: ClosureWorldV1 = nodeWorld): string | undefined {
  for (let current = normalize(directory); ; current = dirname(current)) {
    const candidate = join(current, "tsconfig.json");
    if (world.exists(candidate)) return candidate;
    if (dirname(current) === current) return undefined;
  }
}

/** 🎯️ Decides which file events belong to the served app: a module it transformed, a sibling inside a directory it reads from,
 * a file next to its root, a config dependency of the dev server, or a tsconfig that governs one of its modules (the nearest one
 * per directory plus everything it extends or references, whatever the extended file is called). Every other path — ticket folders, other variants and products,
 * unrelated packages' tsconfigs — is outside the closure and never reaches Vite, so it cannot clear the cache or reload a page. */
export function createSourceClosureV1(options: { readonly root: string; readonly view: ClosureViewV1; readonly configurationDependencies?: () => readonly string[]; readonly world?: ClosureWorldV1 }) {
  const world = options.world ?? nodeWorld, root = options.root === "" ? "" : normalize(options.root);
  let governing: ReadonlySet<string> | undefined, counted = -1;
  const compute = (): ReadonlySet<string> => {
    const found = new Set<string>(), memo = new Map<string, string | undefined>(), queue: string[] = [];
    for (const directory of options.view.trackedDirectories()) {
      if (!memo.has(directory)) memo.set(directory, governingProjectConfigurationV1(directory, world));
      const nearest = memo.get(directory);
      if (nearest !== undefined) queue.push(nearest);
    }
    for (let file = queue.pop(); file !== undefined; file = queue.pop()) {
      if (found.has(file)) continue;
      found.add(file);
      const text = world.read(file);
      if (text !== undefined) queue.push(...projectConfigurationLinksV1(file, text, world));
    }
    return found;
  };
  const governs = (file: string, fresh: boolean): boolean => {
    const directories = options.view.trackedDirectories().length;
    if (fresh || governing === undefined || directories !== counted) { governing = compute(); counted = directories; }
    return governing.has(normalize(file));
  };
  return {
    /** Whether an event on `path` is part of the closure; `fresh` recomputes the governing set (a created or removed file can change which tsconfig is nearest). */
    admits(path: string, fresh = false): boolean {
      const file = normalize(path);
      if (options.configurationDependencies?.().some((dependency) => normalize(dependency) === file) === true) return true;
      const named = isProjectConfigurationFileV1(file);
      if (file.endsWith(".json") && governs(file, fresh && named)) return true;
      if (named) return false;
      if (options.view.tracks(file)) return true;
      const directory = dirname(file);
      return options.view.tracksDirectory(directory) || (root !== "" && directory === root);
    },
    reset(): void { governing = undefined; },
  };
}

export type SourceClosureV1 = ReturnType<typeof createSourceClosureV1>;
