/** 🔣️ Lets node import JSON the way the site's bundler does, without import attributes. */
import { registerHooks } from "node:module";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
registerHooks({
  load: (url, context, next) => (url.endsWith(".json") ? { format: "module", shortCircuit: true, source: `export default ${readFileSync(fileURLToPath(url), "utf8")};` } : next(url, context)),
});
