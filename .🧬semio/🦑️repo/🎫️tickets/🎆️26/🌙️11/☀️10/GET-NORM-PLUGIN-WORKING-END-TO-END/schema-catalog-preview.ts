import { inventorySchemaScopes, renderSchemaCatalog, renderSchemaCatalogDocument } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🧾️schema-scope-catalog/🟦️.ts";
import { loadCatalogTaxonomy } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🔐️taxonomy-authority/🟦️.ts";
import { writeFileSync } from "node:fs";
const inventory = inventorySchemaScopes("/Users/ueli/Documents/semio", loadCatalogTaxonomy());
writeFileSync("/private/tmp/claude-501/s/182659586613/scratchpad/catalog.json", renderSchemaCatalog(inventory.catalog));
writeFileSync("/private/tmp/claude-501/s/182659586613/scratchpad/catalog.md", renderSchemaCatalogDocument(inventory.catalog));
console.log("scopes", Object.keys(inventory.catalog.scopes).length);
