/** 🔬️ Preloaded by bun: applies `VARIANT` (search=>replace pairs, `;;` apart) to the engine sources, to bisect a difference. */
import { plugin } from "bun";
import { readFileSync } from "node:fs";
const pairs = (process.env.VARIANT ?? "").split(";;").filter(Boolean).map((pair) => pair.split("=>>") as [string, string]);
plugin({
  name: "variant",
  setup(build) {
    build.onLoad({ filter: /🟦️\.ts$/u }, (args) => ({ contents: pairs.reduce((text, [from, to]) => text.replace(from, () => to), readFileSync(args.path, "utf8")), loader: "ts" }));
  },
});
