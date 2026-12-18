import type { OwnedBuildPlugin } from "../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts";

const ENTRY = /(?:"([^"]+)"|([A-Za-z_$][\w$]*)):`<svg[^`]*`,?/gu;
const NAME_LISTS = /\[(?:"[^"]+",){20,}"[^"]*"\]/gu;
const EMOJI_ENTRY = /(?:"([^"]+)"|([A-Za-z_$][\w$]*)):"(?=[^"]*[^\x00-\x7f])[^"]*",?/gu;
const SHORTCODE_TOKEN = /:([a-z0-9_+-]+):/gu;
const QUOTED = /["'`]([^"'`\s]+)["'`]/gu;
const LITERAL = /["'`]([a-z0-9][a-z0-9-]*)["'`]/gu;
const PREFIX = /["'`]([a-z0-9]+(?:-[a-z0-9]+)*-)["'`]\s*\+|`([a-z0-9]+(?:-[a-z0-9]+)*-)\$\{/gu;

/** 🔢️ How many icons a chunk must carry to be the icon catalog: a handful of inline vector constants is not one and is never cut. */
export const ICON_CATALOG_MINIMUM_ENTRIES = 100;

/** 🏷️ The names the code outside every catalog entry mentions: a quoted name, or the leading part of one built at run time (`"chevron-" + side`, `` `chevron-${side}` ``). The lists that spell a whole catalog's names out (what a lookup of valid names holds) name nothing in use and are left out. */
export function mentionedIconNames(chunks: Readonly<Record<string, string>>): { readonly names: ReadonlySet<string>; readonly prefixes: ReadonlySet<string> } {
  const names = new Set<string>();
  const prefixes = new Set<string>();
  for (const code of Object.values(chunks)) {
    const rest = code.replace(NAME_LISTS, "[]").replace(ENTRY, "");
    for (const match of rest.matchAll(LITERAL)) names.add(match[1]!);
    for (const match of rest.matchAll(PREFIX)) prefixes.add((match[1] ?? match[2])!);
  }
  return { names, prefixes };
}

/** ✂️ Cuts every icon the rest of the bundle never mentions out of the icon catalog chunks of `chunks` (a catalog being a chunk with at least {@link ICON_CATALOG_MINIMUM_ENTRIES} vector entries) and returns the code of the chunks that changed. A page that shows a few dozen icons by name does not ship the other couple of hundred; an icon named only by a string the bundle assembles at run time without a quoted leading part would be missing, which is why {@link mentionedIconNames} also keeps every icon that leading part begins. */
export function pruneIconCatalogs(chunks: Readonly<Record<string, string>>): Readonly<Record<string, string>> {
  const { names, prefixes } = mentionedIconNames(chunks);
  const used = (name: string): boolean => names.has(name) || [...prefixes].some((prefix) => name.startsWith(prefix));
  const pruned: Record<string, string> = {};
  for (const [file, code] of Object.entries(chunks)) {
    if ([...code.matchAll(ENTRY)].length < ICON_CATALOG_MINIMUM_ENTRIES) continue;
    pruned[file] = code.replace(ENTRY, (entry, quoted: string | undefined, bare: string | undefined) => (used((quoted ?? bare)!) ? entry : ""));
  }
  return pruned;
}

/** 🔢️ How many emoji a chunk must map by shortcode to be the shortcode table. */
export const SHORTCODE_TABLE_MINIMUM_ENTRIES = 500;

/** ✂️ Cuts every shortcode the rest of the bundle never mentions out of the shortcode table of `chunks` (a chunk with at least {@link SHORTCODE_TABLE_MINIMUM_ENTRIES} `name:"emoji"` entries) and returns the code of the chunks that changed: a shortcode is mentioned when the rest of the bundle quotes it or writes it as a `:name:` token. */
export function pruneShortcodeTables(chunks: Readonly<Record<string, string>>): Readonly<Record<string, string>> {
  const rest = Object.values(chunks).map((code) => code.replace(EMOJI_ENTRY, ""));
  const mentioned = new Set<string>();
  for (const code of rest) {
    for (const match of code.matchAll(QUOTED)) mentioned.add(match[1]!);
    for (const match of code.matchAll(SHORTCODE_TOKEN)) mentioned.add(match[1]!);
  }
  const pruned: Record<string, string> = {};
  for (const [file, code] of Object.entries(chunks)) {
    if ([...code.matchAll(EMOJI_ENTRY)].length < SHORTCODE_TABLE_MINIMUM_ENTRIES) continue;
    pruned[file] = code.replace(EMOJI_ENTRY, (entry, quoted: string | undefined, bare: string | undefined) => (mentioned.has((quoted ?? bare)!) ? entry : ""));
  }
  return pruned;
}

/** ✂️ Vite: after the chunks are minified, replaces the code of the chunk holding the icon catalog by {@link pruneIconCatalogs} and that holding the shortcode table by {@link pruneShortcodeTables}.
 * @see ../../../../../../🧰️framework/🔨️modules/🖼️assets/🔣️icons/🤖️generated/🖼️icons/🟦️.ts — the generated catalog of every icon */
export function courseIconCatalogPruneVitePlugin(): OwnedBuildPlugin {
  return {
    name: "architecture-course-icon-catalog-prune",
    apply: "build",
    generateBundle: {
      order: "post",
      handler(_options, bundle) {
        const code = Object.fromEntries(Object.entries(bundle).flatMap(([file, output]) => (typeof output.code === "string" && file.endsWith(".js") ? [[file, output.code] as const] : [])));
        for (const [file, pruned] of Object.entries(pruneIconCatalogs(code))) (bundle[file] as { code: string }).code = code[file] = pruned;
        for (const [file, pruned] of Object.entries(pruneShortcodeTables(code))) (bundle[file] as { code: string }).code = pruned;
      },
    },
  };
}
