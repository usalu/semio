/** 🧫️ Regenerates the shared fill-region fixture from the TypeScript kernel; Rust and the library oracles verify it. */
import { join } from "node:path";
const root = "/Users/ueli/Documents/semio/";
const { Regions } = await import(root + "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🗺️fill-regions/🟦️.ts");
const input = await new Response(Bun.spawn(["python3", join(import.meta.dir, "regions-fixture.py")]).stdout).json();
for (const item of input.cases) {
  const regions = new Regions(item.width, item.height);
  for (const [list, add] of [[item.polygons, "addSurface"], [item.translucent, "addTranslucent"]])
    for (const { paint, points } of list)
      for (let i = 2; i < points.length; i++) regions[add]([points[0], points[i - 1], points[i]], paint);
  for (const line of item.boundaries) regions.addBoundary(line);
  for (const line of item.junctions ?? []) regions.addBoundary(line, true);
  if (item.paints) regions.back(item.paints, item.acrossTargets);
  let step = regions.step();
  while (step.state === "pending") step = regions.step();
  item.regions = step.regions;
  if (item.paints) item.backings = step.backings;
  console.error(item.id, JSON.stringify(step.regions.map((r) => [r.layer, r.paint, r.loops.map((l) => l.length > 12 ? l.length : l.join(" "))])));
}
const body = input.cases.map((item: unknown) => "    " + JSON.stringify(item)).join(",\n");
await Bun.write(root + "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/📐️projection/🧪️tests/🧫️fixtures/🗺️regions/🔣️.json", `{\n  "cases": [\n${body}\n  ]\n}\n`);
