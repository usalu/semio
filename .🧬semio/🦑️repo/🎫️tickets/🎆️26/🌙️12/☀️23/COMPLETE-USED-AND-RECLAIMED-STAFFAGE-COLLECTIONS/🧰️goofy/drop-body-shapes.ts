/** 🧹️ Bun preload for styled-model-preview.ts: takes the realistic 2D shapes of kind `body` out of the clone, because they name solids the styled body does not have (`BodyShapeError`, e.g. used-pergola). Only the 3D soup is read from the clone, so no figure changes. */
import { plugin } from "bun";
import { readFileSync } from "node:fs";

const anchor = "const query = flags.has(\"clip\")";
plugin({
  name: "drop-body-shapes",
  setup(build) {
    build.onLoad({ filter: /styled-model-preview\.ts$/u }, ({ path }) => {
      const source = readFileSync(path, "utf8");
      if (source.split(anchor).length !== 2) throw new Error(`drop-body-shapes: anchor not found once in ${path}`);
      return { loader: "ts", contents: source.replace(anchor, `for (const view of ["elevation", "front", "plan"]) { const geometry = clone.representations[\`\${scale}\`]?.geometry; if (geometry?.[view] !== undefined) geometry[view] = geometry[view].filter((shape: any) => shape.kind !== "body"); }\n${anchor}`) };
    });
  },
});
