import { stat } from "node:fs/promises";
import { resolve } from "node:path";
import { readRequiredCatalogProjectionV1, catalogBuildInventoryV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";

const [component, emitter, variant = "grid3d"] = process.argv.slice(2);
if (!component || !emitter) throw Error("Provide a built WFC component and native descriptor emitter");
for (const [label, file] of [["component", component], ["descriptor emitter", emitter]]) {
 const info = await stat(resolve(file)).catch(() => undefined);
 if (!info?.isFile() || info.size === 0) throw Error("Missing " + label + ": " + file);
}
const projection = readRequiredCatalogProjectionV1();
const inventory = catalogBuildInventoryV1(projection);
const row = inventory.playgrounds.find(row => row.variant === variant && row.pluginId === "wfc");
if (!row || !inventory.plugins.some(row => row.pluginId === "wfc")) throw Error("Managed catalog does not contain the WFC variant and plugin");
console.log(JSON.stringify({ component: resolve(component), emitter: resolve(emitter), variant, app: row.app, port: row.ports.react }));
