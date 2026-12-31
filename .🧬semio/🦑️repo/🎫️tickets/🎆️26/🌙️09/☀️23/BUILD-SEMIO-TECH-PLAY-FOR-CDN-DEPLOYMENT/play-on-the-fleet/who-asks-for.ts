import { runtimeCatalogBuildInventoryV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🏗️build/🟦️.ts";
/** 🔎️ Names every entry of the runtime inventory that is, or depends on, the component given as argument. */
const id = process.argv[2]!, inventory = runtimeCatalogBuildInventoryV1() as unknown as Record<string, readonly Record<string, unknown>[]>;
for (const [kind, rows] of Object.entries(inventory)) if (Array.isArray(rows)) for (const row of rows) { const text = JSON.stringify(row); if (text.includes(`"${id}"`)) console.log(kind, text.slice(0, 420)); }
