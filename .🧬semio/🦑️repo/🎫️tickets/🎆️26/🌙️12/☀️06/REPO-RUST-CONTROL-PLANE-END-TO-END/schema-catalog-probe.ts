import { inventorySchemaScopes, renderSchemaCatalog } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🧾️schema-scope-catalog/🟦️.ts";
const t0=Date.now();
const inv = inventorySchemaScopes(process.argv[2]!);
console.log(Object.keys(inv.catalog.scopes).length, inv.diagnostics.length, inv.placement.length, Date.now()-t0);
