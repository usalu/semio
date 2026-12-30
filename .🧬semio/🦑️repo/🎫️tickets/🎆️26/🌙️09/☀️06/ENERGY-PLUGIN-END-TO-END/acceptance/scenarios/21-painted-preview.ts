/** 🖼️ Verifies a current-revision draw of authored Energy surfaces and visible canvas pixels. */
import {join} from "node:path";
import {distinctInteriorColors, MINIMUM_CANVAS_EDGE} from "../../../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🖼️visible-content/🟦️.ts";
import {example, until, type Scenario} from "../lib.ts";
import {host} from "../model.ts";

export const scenario: Scenario = {id: "painted-preview", title: "The 3D preview draws the current Energy model", async run(context) {
  if (!context.check("BESTEST 600 loaded", await example(context, /bestest[ -]?600\b/iu) !== null)) return;
  const viewport = host(context);
  const currentDraw = () => viewport.evaluate((surface: HTMLElement, minimumEdge: number) => {
    const revision = surface.dataset.worldGeometryRevision;
    if (!revision) return null;
    const meshes: {id: string}[] = JSON.parse(surface.dataset.meshesJson ?? "[]");
    const authored = new Set(meshes.filter(mesh => mesh.id.startsWith("energy-surface-")).map(mesh => mesh.id));
    const instances: {id: string; interactionId?: string; meshId?: string}[] = JSON.parse(surface.dataset.instancesJson ?? "[]");
    const surfaceIds = new Set(instances.filter(instance => authored.has(instance.meshId ?? instance.id)).map(instance => instance.interactionId ?? instance.id));
    for (const [index, canvas] of [...surface.querySelectorAll("canvas")].entries()) {
      const bounds = canvas.getBoundingClientRect();
      if (canvas.dataset.worldGeometryRevision !== revision || !(Number(canvas.dataset.worldGeometryVertices) >= 3) || bounds.width < minimumEdge || bounds.height < minimumEdge) continue;
      const ids: string[] = JSON.parse(canvas.dataset.worldGeometryDrawnIds ?? "[]");
      const id = ids.find(id => surfaceIds.has(id));
      if (id) return {index, revision, id};
    }
    return null;
  }, MINIMUM_CANVAS_EDGE, {timeout: 2000});
  const drawn = await until(currentDraw, 20_000, 250);
  if (!context.check("the current viewport drew an authored surface", drawn) || !drawn?.value) return;
  const {index, revision, id} = drawn.value;
  const png = await viewport.locator("canvas").nth(index).screenshot({animations: "disabled", timeout: 5000});
  const colors = distinctInteriorColors(png);
  const current = await currentDraw();
  context.check("the same preview revision has nonuniform pixels", colors >= 3 && current?.revision === revision && current.index === index, `${id}, ${colors} interior colors`);
  await Bun.write(join(context.out, "painted-preview.png"), png);
}};
