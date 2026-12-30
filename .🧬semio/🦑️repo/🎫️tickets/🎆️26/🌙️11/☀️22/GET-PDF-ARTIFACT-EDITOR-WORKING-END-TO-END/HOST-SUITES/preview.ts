/** 🔬️ Preloads proposed framework files for one test run, without writing them into the shared tree. */
import { plugin } from "bun";
import { readFileSync } from "node:fs";

const files = JSON.parse(readFileSync(process.env.SEMIO_PREVIEW_LIST!, "utf8")) as { suffix: string; file: string }[];
plugin({
  name: "preview",
  setup(build) {
    for (const { suffix, file } of files) build.onLoad({ filter: new RegExp(`${suffix.replaceAll(".", "\\.")}$`, "u") }, () => ({ contents: readFileSync(file, "utf8"), loader: "ts" }));
  },
});
