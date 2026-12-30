/** 🕰️ Runs the engine as it was before the speed work: the changed modules are loaded from their former sources. */
import { registerHooks } from "node:module";
import { readFileSync } from "node:fs";
const former = { "🌓️outline/🟦️.ts": "outline", "🧊️volume/🥽️posed/🟦️.ts": "posed", "🎨️depiction/📐️geometry/🟦️.ts": "geometry", "🧮️evaluation/🟦️.ts": "evaluation" };
registerHooks({
  load: (url, context, next) => {
    const loaded = next(url, context);
    const name = Object.entries(former).find(([end]) => decodeURI(url).endsWith(end))?.[1];
    return name === undefined ? loaded : { ...loaded, source: readFileSync(new URL(`../../🗑️generated/speed/base/${name}.ts`, import.meta.url), "utf8") };
  },
});
