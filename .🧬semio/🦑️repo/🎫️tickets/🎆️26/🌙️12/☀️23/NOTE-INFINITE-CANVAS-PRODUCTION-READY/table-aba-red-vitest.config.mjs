import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const { parsePatch, applyPatch } = require("diff");
const patches = parsePatch(readFileSync(new URL("./🧩️table-aba-red.patch", import.meta.url), "utf8"));
const fixture = JSON.parse(readFileSync(new URL("./🧫️table-aba-red.json", import.meta.url), "utf8"));
export default {
  plugins: [{ name: "table-aba-ticket-overlay", enforce: "pre",
    resolveId(source) { if (source === "./🔢️table-causal-aba.json") return "\0table-aba-ticket-fixture"; },
    load(id) { if (id === "\0table-aba-ticket-fixture") return `export default ${JSON.stringify(fixture)}`; },
    transform(code, id) {
      if (!id.includes("/🧪️tests/🖋️ink-canvas-surface/🟦️.tsx")) return;
      const output = applyPatch(code, patches[0], { fuzzFactor: 0 });
      if (output === false) throw Error("candidate context changed");
      return { code: output, map: null };
    },
  }],
  test: { environment: "jsdom", maxWorkers: 1, minWorkers: 1, include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖋️ink-canvas-surface/🟦️.tsx"] },
};
