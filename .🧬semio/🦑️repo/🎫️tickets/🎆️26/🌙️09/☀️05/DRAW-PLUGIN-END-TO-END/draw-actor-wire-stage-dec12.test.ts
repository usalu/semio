import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const wireSource = resolve("🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts");
const staged = new URL("./🗑️generated/aw/wire.ts", import.meta.url);
let stageLoaded = false;
Bun.plugin({
  name: "draw-staged-actor-wire",
  setup(build) {
    build.onLoad({ filter: /🎭️actor[\\/]🖼️wire-turn[\\/]🔖️turn-result[\\/]🟦️\.ts$/ }, ({ path }) => {
      expect(path).toBe(wireSource);
      stageLoaded = true;
      return { contents: readFileSync(staged, "utf8"), loader: "ts" };
    });
  },
});
const wire = await import(wireSource);
expect(stageLoaded).toBe(true);
const { registerTests1 } = await import("./🗑️generated/aw/laws.ts");
await registerTests1({ describe, expect, it }, wire);
