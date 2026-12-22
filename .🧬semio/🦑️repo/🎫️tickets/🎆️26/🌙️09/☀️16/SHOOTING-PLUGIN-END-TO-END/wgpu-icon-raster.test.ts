import { readFileSync } from "node:fs";
import { expect, test } from "bun:test";
import cases from "./wgpu-icon-raster-cases.json";

const engine = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine";
const interaction = readFileSync(`${engine}/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🦀️.rs`, "utf8");
const preview = readFileSync(`${engine}/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/🦀️.rs`, "utf8");
const preparation = interaction.slice(interaction.indexOf("fn prepare_slot_step("), interaction.indexOf("fn paint_slot_step("));
const admittedKinds = preparation.match(/SlotContent::Scene\(scene\) if matches!\(scene\.component_kind, ([^)]+)\) => scene\.host_id\.as_str\(\)/)?.[1];

test("raster owners follow the mounted scene host and preserve the authored 2D roster", () => {
  expect(admittedKinds).toBeDefined();
  const actual = cases.map(({ kind }) => ({
    kind,
    fundedSceneRaster: admittedKinds!.split(" | ").includes(`SurfaceKind::${kind}`),
    authoredRoster: kind === "Canvas2d" && preparation.includes("let canvas = scene.canvas_2d.as_ref()?;"),
  }));
  expect(actual).toEqual(cases);
  expect(preparation).toContain("mounted_raster::ensure_surface(host_id, turn)");
  expect(preview).toContain("svg_panes::observe(&scene.host_id,");
});
