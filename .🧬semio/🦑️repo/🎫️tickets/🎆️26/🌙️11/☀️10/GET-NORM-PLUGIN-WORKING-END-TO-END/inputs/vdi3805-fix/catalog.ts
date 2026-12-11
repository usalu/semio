import { inventorySchemaScopes, renderSchemaCatalog, renderSchemaCatalogDocument } from "/Users/ueli/.l/3f08/st-agent-34004e/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/../🔍️discovery/🧾️schema-scope-catalog/🟦️.ts";
import { loadCatalogTaxonomy } from "/Users/ueli/.l/3f08/st-agent-34004e/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🔐️taxonomy-authority/🟦️.ts";
import { writeFileSync } from "node:fs";
const t = loadCatalogTaxonomy();
const inv = inventorySchemaScopes("/Users/ueli/.l/3f08/st-agent-34004e", t);
writeFileSync("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated/vdi3805-fix/stage/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️schema-catalog.json", renderSchemaCatalog(inv.catalog));
writeFileSync("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated/vdi3805-fix/stage/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📓️schema-catalog.md", renderSchemaCatalogDocument(inv.catalog));
console.log(Object.keys(inv.catalog.scopes).length, inv.diagnostics.length);
