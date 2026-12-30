import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
const opening = await readFile(new URL("./ifc-wall-opening-shared-candidate.txt", import.meta.url), "utf8");
const filling = await readFile(new URL("./ifc-window-fill-candidate.txt", import.meta.url), "utf8");
const target = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🏗️authoring/wall.ts");
plugin({ name: "window-fill-overlay", setup(build) {
  build.onLoad({ filter: /🏗️authoring\/wall\.ts$/ }, async args => {
    const source = await readFile(args.path, "utf8"), before = 'import { ifcReal } from "../../🚪️io/step.ts";';
    if (source.split(before).length !== 2) throw Error("overlay source drift");
    return { contents: source.replace(before, 'import { ifcReal, ifcNumber } from "../../🚪️io/step.ts";') + opening + filling, loader: "ts", resolveDir: dirname(args.path) };
  });
  build.onLoad({ filter: /ifc-door-fill\.ts$/ }, () => ({ contents: `export { insertIfc4x3DoorFillingSteps } from ${JSON.stringify(target)};`, loader: "ts" }));
} });
