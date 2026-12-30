import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { DEFAULT_PRINT_PROFILE, resolveRepresentation } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";
import { defaultDepictionOptions, depictDrawing } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { Color, Vector3, Triangle, ShapeUtils, Vector2 } from "three";
import { getHouseSite } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { outdoorActivity, houseFinish } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import { houseContext, withHouseContext, withHouseStyle } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import fixture from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🌳️house-context/🔣️.json";

for (const {house, month, denominators} of fixture.elevationChecks) for (const denominator of denominators) test("elevation-print-" + house + "-" + denominator, () => {
  const asset = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/" + house + "/🔣️.json", "utf8")).asset;
  const result = resolveRepresentation(withHouseContext(asset, month), {denominator}, DEFAULT_PRINT_PROFILE);
  if (result.kind === "unsuitable") throw new Error(JSON.stringify(result.suitability.violations).slice(0, 1000));
  expect(result.kind).toBe("authored");
}, 180000);

for (const [id] of fixture.sites) test("ordinary-print-" + id, () => {
  const asset = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/" + id + "/🔣️.json", "utf8")).asset;
  const scale = { denominator: fixture.printCheck.denominator };
  for (const month of fixture.printCheck.months) {
    const result = resolveRepresentation(withHouseContext(asset, month), scale, DEFAULT_PRINT_PROFILE);
    expect(result.kind).toBe("authored");
  }
});

for(const {house} of fixture.courts) test("court-roof-plan-"+house,()=>{
  const asset = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/" + house + "/🔣️.json", "utf8")).asset;
  for(const month of [1,7]){
    const view=withHouseContext(asset,month);
    for(const denominator of [50,100,200]){
      const plan=view.representations[denominator].drawings.find(d=>d.kind==="roof-plan");
      expect(plan.geometry.some(s=>s.id==="visitor-play")).toBe(month===7);
      const options=defaultDepictionOptions("realistic","dark-line","en",denominator);
      expect(depictDrawing(view,denominator,"roof-plan",options)).toBeDefined();
    }
  }
});

for (const [house] of fixture.sites) for (const month of fixture.printCheck.months) test("site-print-" + house + "-" + month, () => {
  const { drawing, denominator } = fixture.printCheck;
  const asset = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/" + house + "/🔣️.json", "utf8")).asset;
  const view = withHouseContext(asset, month);
  const options = defaultDepictionOptions("realistic", "dark-line", "en", denominator);
  expect(depictDrawing(view, denominator, drawing, options)).toBeDefined();
});

for (const [id, sculpture, roofCount, petalCount] of fixture.sites) test(String(id), () => {
  const asset = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/" + id + "/🔣️.json", "utf8")).asset;
  const palettes = new Set();
  const az = getHouseSite(String(id))!.northAzimuth * Math.PI / 180;
  expect(outdoorActivity(6, 23)).toBe("sheltered");
  expect(outdoorActivity(6, 12, { rainShare: 2 })).toBe("sheltered");
  expect(outdoorActivity(2, 12, { rainShare: 1, snowM: 0.1 })).toBe("snow");
  for (const month of fixture.months) {
    const { solids, plan, materials } = houseContext(asset, month);
    expect(solids.every(s => /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/.test(s.id))).toBe(true);
    for (const prefix of ["bed-", "edging-"]) {
      const bands = solids.filter(s => s.id.startsWith(prefix));
      expect(bands.length).toBe(fixture.borderCount);
      for (const band of bands) {
        const ring = plan.find(s => s.id===band.id);
        const area = Math.abs(ShapeUtils.area(ring.points.map(([x,z])=>new Vector2(x,z))));
        const vertices=band.vertices.map(p=>new Vector3(...p));
        const surface=band.triangles.map(([a,b,c])=>new Triangle(vertices[a],vertices[b],vertices[c]));
        const projection=surface.reduce((sum,t)=>sum+t.getArea()*Math.max(0,t.getNormal(new Vector3()).y),0);
        expect(projection).toBeCloseTo(area,6);
        const edges=new Map();
        for(const [a,b,c] of band.triangles) for(const [i,j] of [[a,b],[b,c],[c,a]]) {
          const key=Math.min(i,j)+":"+Math.max(i,j);
          edges.set(key,(edges.get(key)??0)+(i<j?1:-1));
        }
        expect([...edges.values()].every(value=>value===0)).toBe(true);
        if(prefix==="bed-") for(let k=0;k<ring.points.length/2;k++){
          const left=new Vector2(...ring.points[k]), right=new Vector2(...ring.points.at(-1-k));
          expect(left.distanceTo(right)).toBeGreaterThanOrEqual(fixture.minimumBorderWidthM);
        }
      }
    }
    palettes.add(materials.map(m => m.colour).join());
    expect(new Set(solids.map(s => s.id)).size).toBe(solids.length);
    for (const slot of fixture.strata) {
      const visible = !fixture.dormant.some(d => d.house === id && d.role === slot && d.months.includes(month));
      expect(plan.some(s => s.id.startsWith("garden-" + slot + "-"))).toBe(visible);
      expect(solids.some(s => s.id.startsWith("garden-" + slot + "-"))).toBe(visible);
    }
    for (const [name, count] of [["roof", roofCount], [sculpture, petalCount]]) {
      const panels = solids.filter(s => s.id.startsWith("pv-" + name + "-"));
      expect(panels.length).toBe(count);
      for (const panel of panels) {
        if (panel.kind !== "polyhedron") throw Error(panel.id);
        const ring = plan.find(s => s.id === panel.id);
        if (ring?.kind !== "poly") throw Error(panel.id);
        const area = Math.abs(ShapeUtils.area(ring.points.map(([x, z]) => new Vector2(x, z))));
        const vertices = panel.vertices.map(p => new Vector3(...p));
        const triangles = panel.triangles.slice(0, 2).map(([a, b, c]) => new Triangle(vertices[a], vertices[b], vertices[c]));
        const projected = triangles.reduce((sum, t) => sum + t.getArea() * t.getNormal(new Vector3()).y, 0);
        expect(projected).toBeCloseTo(area, 6);
        if (name === "roof") {
          const n = triangles[0].getNormal(new Vector3());
          expect(n.x * Math.sin(az) + n.z * Math.cos(az)).toBeCloseTo(Math.sin(Math.PI / 15), 6);
        }
      }
    }
    const model = withHouseContext(asset, month);
    const arrows = model.representations[500].drawings.find(d => d.kind === "site-plan").geometry.filter(s => ["north-arrow", "view-arrow"].includes(s.id));
    expect(arrows.length).toBe(2);
    for (const arrow of arrows) {
      const axis = new Vector2(...arrow.points[0]).sub(new Vector2(...arrow.points[2])).normalize();
      const bearing = arrow.id === "north-arrow" ? 0 : getHouseSite(String(id))!.viewAzimuth;
      const expected = new Vector2(0, -1).rotateAround(new Vector2(), bearing * Math.PI / 180 - az);
      expect(axis.distanceTo(expected)).toBeLessThan(1e-8);
    }
    for (const shapes of Object.values(model.representations[50].geometry)) expect(shapes.some(s => s.id.startsWith("pv-"))).toBe(true);
    expect(model.volumes[50].body.length).toBe(asset.volumes[50].body.length + solids.length);
    expect(model.representations[500].drawings.find(d => d.kind === "site-plan").geometry.some(s => s.id.startsWith("pv-"))).toBe(true);
  }
  expect(palettes.size).toBeGreaterThan(1);
  const model = withHouseContext(asset, 6);
  const snow = withHouseContext(asset, 6, "play", "snow");
  for (const weather of fixture.finishWeather) {
    const finish = houseFinish(weather);
    expect(finish).toBe(weather.look);
    const view = withHouseContext(asset, 6, "play", finish);
    const lawn = asset.materials.find(m=>m.id==="lawn");
    const expected = new Color(lawn.colour).convertLinearToSRGB().lerp(new Color(weather.tint).convertLinearToSRGB(), weather.mix).convertSRGBToLinear().getHexString();
    expect(view.materials.find(m=>m.id==="lawn").colour).toBe("#"+expected);
    expect(view.materials.find(m=>m.id==="soil")).toBe(asset.materials.find(m=>m.id==="soil"));
    expect(view.volumes[50].thermal).toBe(asset.volumes[50].thermal);
    expect(view.volumes[50].body.filter(s=>s.id.startsWith("pv-"))).toEqual(model.volumes[50].body.filter(s=>s.id.startsWith("pv-")));
  }
  for (const name of ["retro", "goofy", "manga", "aquarell", "futuristic"]) {
    const { style } = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🎭️styles/" + name + "/🔣️.json", "utf8"));
    const { rendition } = JSON.parse(readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/" + id + "/🎭️styles/" + name + "/🔣️.json", "utf8"));
    const view = withHouseStyle(model, { style, rendition }).rendition;
    const frozen = withHouseStyle(snow, { style, rendition }).rendition;
    const lawns = (v) => v.volumes[50].body.filter(s => s.material === "lawn").map(s => s.swatch);
    expect(lawns(frozen).every(id => !!style.swatches[id])).toBe(true);
    expect(lawns(frozen)).not.toEqual(lawns(view));
    for (const volume of Object.values(view.volumes)) expect(volume.body.some(s => s.id.startsWith("pv-") && style.swatches[s.swatch])).toBe(true);
    for (const rep of Object.values(view.representations)) expect(rep.geometry.plan.some(s => s.id.startsWith("garden-") && style.swatches[s.swatch])).toBe(true);
  }
});
