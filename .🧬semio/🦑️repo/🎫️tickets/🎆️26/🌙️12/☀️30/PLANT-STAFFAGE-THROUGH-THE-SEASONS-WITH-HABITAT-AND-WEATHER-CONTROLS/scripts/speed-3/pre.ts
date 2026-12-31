import { plugin } from "bun";
import { existsSync, readFileSync } from "node:fs";
const root = "/🧍️staffage/🔨️modules/";
const dirs = (process.env.SIDE ?? "base").split(",").map((d) => `/private/tmp/claude-501/s/257783524748/scratchpad/speed3/${d}`);
plugin({ name: "speed-3", setup(build) {
  build.onLoad({ filter: /🧍️staffage\/🔨️modules\/.*\.ts$/u }, (args) => {
    const rel = args.path.slice(args.path.indexOf(root) + root.length);
    const own = dirs.map((d) => `${d}/${rel}`).find((p) => existsSync(p)) ?? args.path;
    return { contents: readFileSync(own, "utf8"), loader: "ts" };
  });
} });
