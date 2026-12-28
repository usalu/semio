import { readFileSync } from "node:fs";
import { registerHooks } from "node:module";
registerHooks({
  load(url, context, nextLoad) {
    if (url.startsWith("file:") && url.endsWith(".json") && !url.includes("/node_modules/") && !context.importAttributes.type) {
      const value = JSON.parse(readFileSync(new URL(url), "utf8"));
      return { format: "module", source: "export default JSON.parse(" + JSON.stringify(JSON.stringify(value)) + ");", shortCircuit: true };
    }
    return nextLoad(url, context);
  },
});
