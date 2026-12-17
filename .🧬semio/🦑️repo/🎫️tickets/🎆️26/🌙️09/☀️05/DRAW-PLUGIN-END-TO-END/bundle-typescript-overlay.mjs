import { resolve } from "node:path";
const overlay = new Map(Object.entries(await Bun.file(process.argv[2]).json()));
const inputs = [...overlay.keys()].filter(file => file.endsWith("draw-archive-read-bounds.test.ts") || (file.includes("🪟️spawned-program-session/📦️signed-archive/") && file.endsWith(".ts")));
if (inputs.length !== 2) throw new Error("Missing test inputs");
for (const [index, input] of inputs.entries()) {
  const built = await Bun.build({
    entrypoints: [input], target: "bun", external: ["bun:test"], tsconfig: resolve("tsconfig.json"),
    plugins: [{ name: "exact source overlay", setup(build) {
      build.onLoad({filter: /\.[cm]?[jt]sx?$|\.json$/}, args => {
        const contents = overlay.get(resolve(args.path));
        if (contents === undefined) return;
        const loader = args.path.endsWith(".json") ? "json" : args.path.endsWith(".tsx") ? "tsx" : "ts";
        return {contents, loader};
      });
    } }],
  });
  const result = built.outputs[0];
  if (!built.success || result === undefined) throw new AggregateError(built.logs, "Failed staged test bundle");
  await Bun.write(resolve(process.argv[3], "export-" + index + ".test.js"), result);
}
