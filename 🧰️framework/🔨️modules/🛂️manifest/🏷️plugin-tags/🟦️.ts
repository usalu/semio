import { compileJsonSchemaSubset } from "../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import type { PluginManifest } from "../🗣️contributions-and-examples/🟦️.ts";

const tagSchema = schema.$defs.PluginTags;
const tags = compileJsonSchemaSubset(tagSchema);

/** 🛡️ Admits exact plugin tag groups within the manifest schema’s bounds. */
export function validPluginTags(value: unknown): value is readonly string[] {
  return Array.isArray(value) && value.length <= tagSchema.maxItems && tags.validate(value).length === 0;
}

function comparePluginIds(left: string, right: string): number {
  const a = left[Symbol.iterator](), b = right[Symbol.iterator]();
  for (;;) {
    const x = a.next(), y = b.next();
    if (x.done || y.done) return Number(y.done ?? false) - Number(x.done ?? false);
    const difference = x.value.codePointAt(0)! - y.value.codePointAt(0)!;
    if (difference !== 0) return difference;
  }
}

/** 🏷️ Returns the distinct plugin IDs in an exact tag group in UTF-8 order.
 * @see ../🧾️plugin-manifest/🦀️.rs */
export function pluginIdsForTag(manifests: readonly Pick<PluginManifest, "pluginId" | "tags">[], tag: string): string[] {
  return [...new Set(manifests.filter(manifest => manifest.tags?.includes(tag)).map(manifest => manifest.pluginId))].sort(comparePluginIds);
}

