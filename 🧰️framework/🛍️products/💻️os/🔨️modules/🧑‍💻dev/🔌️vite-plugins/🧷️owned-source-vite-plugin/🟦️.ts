/** 🧷️ Serves every workspace source file from the source snapshot the serving run owns, so the host and its translations stay what the components were built from. Resolution and content come from the same tree; module ids keep the workspace path. What the run generates itself (`🤖️generated`) stays live. Outside this rule: dependency pre-bundling, static and public folders, `index.html` and CSS `@import` or content scanning that reads files without a module request.
 * @see ./🔣️.json
 * @see ./🧪️tests/🟦️.ts */
import { readFileSync, statSync } from "node:fs";
import { dirname, extname, isAbsolute, join, relative, resolve, sep } from "node:path";
import type { Plugin } from "vite";
import policy from "./🔣️.json" with { type: "json" };

const is = (path: string, kind: "isFile" | "isDirectory"): boolean => { try { return statSync(path)[kind](); } catch { return false; } };
const split = (id: string): readonly [string, string] => { const at = id.search(/[?#]/u); return at < 0 ? [id, ""] : [id.slice(0, at), id.slice(at)]; };
const refusal = (key: keyof typeof policy.texts, path: string): Error => {
  const chosen = process.env.SEMIO_LANGUAGE, languages = chosen === "en" || chosen === "de" ? [chosen] as const : ["en", "de"] as const;
  return new Error(languages.map((language) => policy.texts[key][language].replace("{path}", path)).join(" | "));
};

/** 🧷️ The plugin of the run that owns `snapshot`, or none for ordinary interactive development. */
export function ownedSourceVitePlugins(workspace: string, snapshot: string | undefined): Plugin[] {
  if (snapshot === undefined || snapshot === "") return [];
  const live = resolve(workspace), held = resolve(snapshot);
  if (held === live || !is(held, "isDirectory")) throw refusal("notSnapshot", held);
  const covered = (path: string): string | undefined => {
    const local = relative(live, path), parts = local.split(sep);
    if (local === "" || isAbsolute(local) || parts[0] === ".." || parts.some((part) => policy.liveSegments.includes(part))) return undefined;
    return parts.length > 1 ? is(join(held, parts[0]!), "isDirectory") ? local : undefined : is(join(held, local), "isFile") || is(join(live, local), "isFile") ? local : undefined;
  };
  const frozen = (path: string): string | undefined => [path, ...policy.extensions.map((extension) => path + extension), ...policy.extensions.map((extension) => join(path, `index${extension}`))].find((candidate) => { const local = covered(candidate); return local !== undefined && is(join(held, local), "isFile"); });
  const admit = (path: string): void => { const local = covered(path); if (local !== undefined && !is(join(held, local), "isFile") && is(path, "isFile")) throw refusal("notInRun", local.split(sep).join("/")); };
  let root = live;
  return [{
    name: "semio-owned-source",
    enforce: "pre",
    apply: "serve",
    configResolved(config) { root = resolve(config.root); },
    async resolveId(source, importer, options) {
      if (source.startsWith("\0")) return null;
      const [bare, query] = split(source);
      const path = bare.startsWith("/@fs/") ? resolve(bare.slice(process.platform === "win32" ? 5 : 4))
        : bare.startsWith(".") && importer !== undefined ? resolve(dirname(split(importer)[0]), bare)
          : isAbsolute(bare) && covered(resolve(bare)) !== undefined && (is(bare, "isFile") || frozen(resolve(bare)) !== undefined) ? resolve(bare)
            : bare.startsWith("/") ? join(root, bare) : undefined;
      const held = path === undefined ? undefined : frozen(path);
      if (held !== undefined) return held + query;
      const resolved = await this.resolve(source, importer, { ...options, skipSelf: true });
      if (resolved && !resolved.external) admit(split(resolved.id)[0]);
      return resolved;
    },
    load(id) {
      if (id.startsWith("\0")) return null;
      const [path, query] = split(id), local = covered(path);
      if (local === undefined || !policy.extensions.includes(extname(path))) return null;
      const keys = [...new URLSearchParams(query.slice(1)).keys()], raw = keys.includes("raw");
      if (!raw && !keys.every((key) => policy.moduleQueries.includes(key))) return null;
      if (!is(join(held, local), "isFile")) { admit(path); return null; }
      const text = readFileSync(join(held, local), "utf8");
      return raw ? `export default ${JSON.stringify(text)};` : text;
    },
  }];
}
