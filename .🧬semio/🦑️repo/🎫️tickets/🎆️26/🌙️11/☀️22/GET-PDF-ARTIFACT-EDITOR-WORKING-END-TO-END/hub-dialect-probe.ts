import { readHubBinSource, readTrustedCatalogSource } from "/Users/ueli/Documents/semio/🌎️hub/🧪️testing/📖️source-readers/🟦️.ts";
const root = "/Users/ueli/Documents/semio";
const hub = readHubBinSource(root), at = hub.indexOf("\nmod tests {"), production = at < 0 ? hub : hub.slice(0, at), catalog = readTrustedCatalogSource(root);
for (const [source, needle] of [[catalog, "pub parent_dialect: semio_framework::ArtifactDialect"], [production, "parent_dialect: selected.parent_dialect"], [production, "parent_dialect: DocumentOpenParentDialectV1 {"], [production, "selection.parent_dialect != authority.parent_dialect"], [production, "selected.parent_dialect != authority.parent_dialect"]] as const) console.log(source.includes(needle), needle);
console.log("mod tests at", at, "of", hub.length);
