/** 🕰️ Runs the engine as it was before the speed work (preloaded by bun): the changed modules are loaded from their former sources. */
import { plugin } from "bun";
import { readFileSync } from "node:fs";
const former: readonly (readonly [string, string])[] = [["🌓️outline/🟦️.ts", "outline"], ["🧊️volume/🥽️posed/🟦️.ts", "posed"], ["🎨️depiction/📐️geometry/🟦️.ts", "geometry"], ["🧮️evaluation/🟦️.ts", "evaluation"]];
plugin({
  name: "former-engine",
  setup(build) {
    build.onLoad({ filter: /(outline|posed|geometry|evaluation)\/.*\.ts$|🟦️\.ts$/u }, (args) => {
      const name = former.find(([end, key]) => args.path.endsWith(end) && (process.env.ONLY === undefined || process.env.ONLY === key))?.[1];
      return { contents: readFileSync(name === undefined ? args.path : new URL(`../../🗑️generated/speed/base/${name}.ts`, import.meta.url), "utf8"), loader: "ts" };
    });
  },
});
