/** 🎚️ Renders every slider end of every example into one sheet per example: `node extremes.ts <outDir>`. */
import { mkdirSync, readdirSync, readFileSync, existsSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { createCanvas, loadImage } from "@napi-rs/canvas";
import { evaluate, readGraph, render } from "../../../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🧪️tests/🧩️geometry/🟦️.ts";

const root = fileURLToPath(new URL(`${encodeURI("../../../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/")}`, import.meta.url));
const out = process.argv[2]!;
mkdirSync(out, { recursive: true });
for (const folder of readdirSync(root)) {
  const asset = `${root}${folder}/🖼️assets/🗣️.dsl.semio`;
  if (!existsSync(asset) || folder.endsWith("demo")) continue;
  const graph = readGraph(readFileSync(asset, "utf8"));
  const sliders = Object.entries(graph.sliders);
  const canvas = createCanvas(sliders.length * 300, 600);
  const context = canvas.getContext("2d");
  for (const [column, [id, slider]] of sliders.entries())
    for (const [row, end] of [slider.min, slider.max].entries()) {
      context.drawImage(await loadImage(render(evaluate(graph, { [id]: end }).layers, 300)), column * 300, row * 300);
      context.fillStyle = "black";
      context.fillText(`${id}=${end}`, column * 300 + 6, row * 300 + 12);
    }
  writeFileSync(`${out}/${folder.replace(/^[^a-z]+/, "")}.png`, canvas.toBuffer("image/png"));
}
