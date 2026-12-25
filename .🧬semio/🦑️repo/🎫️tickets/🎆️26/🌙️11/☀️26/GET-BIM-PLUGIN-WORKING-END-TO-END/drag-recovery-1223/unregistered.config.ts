/** 🗂️ The renderer's Vitest config with the document load gate's suite, which no list of it names. `BASE_CONFIG` names the config. */
import { relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";
const loaded = (await import(pathToFileURL(process.env.BASE_CONFIG!).href)).default;
const config = await (typeof loaded === "function" ? loaded({ command: "serve", mode: "test" }) : loaded);
const suite = relative(config.test.root, resolve(process.env.BASE_CONFIG!, "../../../../../🧪️tests/⏳️document-load-gate/🟦️.ts")).replaceAll("\\", "/");
export default { ...config, test: { ...config.test, include: [suite] } };
