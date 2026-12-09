import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const load = (path: string) => import(pathToFileURL(resolve(path)).href);
const modules = process.argv[2];
if (!modules) throw Error("Provide the browser publication's module directory");

const { repoPlaywrightBrowsersPath } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts");
process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(process.cwd());
const { MODULE_PLUGIN_ROUTE, MODULE_BRIDGE_FILE } = await load("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts");
const { verifyBimGuest } = await load("🌎️hub/🧩️compositions/🏙️bim/🧪️tests/🌐️guest/🟦️.ts");
const receipt = await Bun.file(resolve(modules, "🏬️bim/🧾️receipt.json")).json();

console.log("Testing BIM browser publication", receipt.wasmSha256);
await verifyBimGuest(resolve(modules), { pluginId: "bim", moduleUrl: `${MODULE_PLUGIN_ROUTE}/🏬️bim/${MODULE_BRIDGE_FILE}` }, AbortSignal.timeout(90_000));
console.log("The BIM editor and viewer opened, reported their configuration, and closed in Chromium");
