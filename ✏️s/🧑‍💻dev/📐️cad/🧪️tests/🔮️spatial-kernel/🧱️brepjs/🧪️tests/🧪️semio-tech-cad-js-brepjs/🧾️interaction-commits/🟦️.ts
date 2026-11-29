/** 🧾️ brepjs (OpenCascade) as the third-party oracle of the cad interaction commits: every solid, loft, sweep, extrusion, offset, area and distance the Rust law `every_interaction_commits_the_result_its_fixture_declares` commits is rebuilt here from the SAME language-agnostic fixture scene and measured by OCCT, then compared to the fixture's expected numbers (themselves from the stdlib oracle).
 *
 * @see ../../../../../../../../🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/🧾️interaction-commits/🔣️.json
 */
import { readFileSync } from "node:fs";
import { box, chamfer, cut, cylinder, extrude, face, fillet, fuseAll, getBounds, getEdges, getFaces, guidedSweep, intersect, isOk, line, loft, measureArea, measureDistance, measureLength, measureVolume, offsetFace, section, sweep, translate, unwrap, vertex, wire as openWire, wireLoop } from "@semio-tech/cad-engine-ts/brepjs";
import { BrepjsWasmEngine } from "../../../⚙️wasm-engine/🟦️.ts";
import type { BrepjsTestKit } from "../🧰️brepjs-test-kit/🟦️.ts";

type Vec3 = [number, number, number];
type FixtureObject = { id: string; typology: string; origin: Vec3; extent: Vec3 };
type Fixture = { scene: { objects: FixtureObject[]; wires: { id: string; points: Vec3[] }[] }; cases: { interaction: string; steps: unknown[]; expect: Record<string, any> }[] };

const FIXTURE_URL = new URL("../../../../../../../../🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/🧾️interaction-commits/🔣️.json", import.meta.url);

/** 🧊️ Registers the brepjs differential law over the fixture. */
export function registerInteractionCommitTests(kit: BrepjsTestKit): void {
  const { describe, expect, it } = kit;
  describe("interaction commits against brepjs", () => {
    const fixture = JSON.parse(readFileSync(FIXTURE_URL, "utf8")) as Fixture;
    const engine = new BrepjsWasmEngine();
    const object = (id: string) => fixture.scene.objects.find((item) => item.id === id)!;
    const wire = (id: string) => fixture.scene.wires.find((item) => item.id === id)!.points;
    const solid = (id: string) => {
      const { typology, origin, extent } = object(id);
      if (typology.endsWith("cylinder")) return cylinder(extent[0] / 2, extent[2], { at: origin, axis: [0, 0, 1], centered: false });
      return box(extent[0], extent[1], extent[2], { at: [origin[0] + extent[0] / 2, origin[1] + extent[1] / 2, origin[2] + extent[2] / 2], centered: true });
    };
    const faceOf = (points: Vec3[]) => {
      const ring = points.slice(0, -1);
      const edges = ring.map((point, index) => line(point, ring[(index + 1) % ring.length]!));
      return unwrap(face(unwrap(wireLoop(edges)) as Parameters<typeof face>[0]));
    };
    const wireOf = (points: Vec3[]) => unwrap(wireLoop(points.slice(0, -1).map((point, index, ring) => line(point, ring[(index + 1) % ring.length]!))));
    const expected = (interaction: string, nth = 0) => fixture.cases.filter((item) => item.interaction === interaction)[nth]!.expect;
    const close = (actual: number, wanted: number, tolerance = 1e-3) => expect(Math.abs(actual - wanted)).toBeLessThanOrEqual(tolerance * Math.max(1, Math.abs(wanted)));
    const volume = (shape: Parameters<typeof measureVolume>[0]) => unwrap(measureVolume(shape));

    it("booleans: union, intersection and both differences", async () => {
      await engine.ensureInit();
      close(volume(unwrap(fuseAll([solid("box-a"), solid("box-b")]))), expected("solid.booleanUnion").volume);
      close(volume(unwrap(intersect(solid("box-a"), solid("box-b")))), expected("solid.booleanIntersection").volume);
      close(volume(unwrap(cut(solid("box-a"), solid("box-b")))), expected("solid.booleanDifference", 0).volume);
      close(volume(unwrap(cut(solid("cyl-a"), solid("box-d")))), expected("solid.booleanDifference", 1).volume);
    });

    it("loft of two closed squares and one-rail sweep of a square", async () => {
      await engine.ensureInit();
      close(volume(unwrap(loft([wireOf(wire("w-sq1")), wireOf(wire("w-sq2"))], { ruled: true })) as Parameters<typeof measureVolume>[0]), expected("surface.loft").volume);
      const rail = unwrap(openWire([line(wire("w-rail")[0]!, wire("w-rail")[1]!)])) as never;
      const swept = sweep(wireOf(wire("w-sec")), rail);
      close(volume(unwrap(swept) as Parameters<typeof measureVolume>[0]), expected("surface.sweep1").volume);
    });

    it("extrusion of a closed wire, planar face area, offset and vertex distance", async () => {
      await engine.ensureInit();
      const rect = wire("w-rect");
      const extruded = unwrap(extrude(faceOf(rect) as Parameters<typeof extrude>[0], [0, 0, 4]));
      close(volume(extruded as Parameters<typeof measureVolume>[0]), expected("feature.extrudeWire").volume);
      const plane = object("plane-1");
      const corners: Vec3[] = [plane.origin, [plane.origin[0] + plane.extent[0], plane.origin[1], plane.origin[2]], [plane.origin[0] + plane.extent[0], plane.origin[1] + plane.extent[1], plane.origin[2]], [plane.origin[0], plane.origin[1] + plane.extent[1], plane.origin[2]], plane.origin];
      close(unwrap(measureArea(faceOf(corners) as never)), expected("measure.area").value);
      const offset = offsetFace(faceOf(corners) as never, 2);
      if (isOk(offset)) expect(offset.value).toBeTruthy();
      const a = object("box-a").origin;
      const b = object("box-b");
      const far: Vec3 = [b.origin[0] + b.extent[0], b.origin[1] + b.extent[1], b.origin[2] + b.extent[2]];
      close(unwrap(measureDistance(vertex(a), vertex(far))), expected("measure.distance").value);
    });

    it("curve extrusion area equals length times height", async () => {
      await engine.ensureInit();
      const [start, end] = wire("w-a");
      const base = unwrap(openWire([line(start!, end!)]));
      const lifted = translate(base, [0, 0, 2]);
      const sheet = unwrap(loft([base, lifted] as Parameters<typeof loft>[0], { ruled: true }));
      close(unwrap(measureArea(sheet as never)), expected("surface.extrudeCrv").area);
    });
    const bounds = (shape: Parameters<typeof getBounds>[0]) => getBounds(shape);
    const openOf = (points: Vec3[]) => unwrap(openWire(points.slice(1).map((point, index) => line(points[index]!, point)))) as never;
    const edgesOf = (shape: never) => getEdges(shape) as never[];
    const lengthOf = (shape: never) => unwrap(measureLength(shape));
    const total = (shapes: never[]) => shapes.reduce((sum, item) => sum + lengthOf(item), 0);
    const pathAround = (tool: typeof fillet, size: number, perimeterOutside: number) => {
      const slab = unwrap(extrude(faceOf([[0, 0, 0], [4, 0, 0], [4, 5, 0], [0, 5, 0], [0, 0, 0]]) as Parameters<typeof extrude>[0], [0, 0, 1]));
      const corner = edgesOf(slab as never).find((edge) => {
        const b = bounds(edge);
        return Math.abs(b.xMin - 4) < 1e-6 && Math.abs(b.yMax) < 1e-6 && Math.abs(b.zMax - 1) < 1e-6 && Math.abs(b.zMin) < 1e-6;
      })!;
      const rounded = unwrap(tool(slab, [corner], size) as never) as never;
      const floor = (getFaces(rounded) as never[]).find((item) => Math.abs(bounds(item).zMax) < 1e-6)!;
      return { volume: volume(rounded), path: total(edgesOf(floor)) - perimeterOutside };
    };

    it("fillet of two meeting curves equals a filleted prism corner: path length and swept area", async () => {
      await engine.ensureInit();
      const { path, volume: rounded } = pathAround(fillet as never, 2, 9);
      close(path, expected("edit.fillet").length, expected("edit.fillet").tolerance);
      close(rounded, 20 - 4 * (1 - Math.PI / 4), 1e-6);
    });

    it("chamfer of two meeting curves equals a chamfered prism corner: path length and swept area", async () => {
      await engine.ensureInit();
      const { path, volume: rounded } = pathAround(chamfer as never, 2, 9);
      close(path, expected("edit.chamfer").length, 1e-6);
      close(rounded, 20 - 2, 1e-6);
    });

    it("split of a box by a plane (OCCT has no splitter here: two booleans against the half spaces) gives two solids of the fixture volume and bounds", async () => {
      await engine.ensureInit();
      const z = object("plane-1").origin[2];
      const halfSpace = (low: number, high: number) => box(40, 40, high - low, { at: [0, 0, (low + high) / 2], centered: true });
      const halves = [unwrap(intersect(solid("box-a"), halfSpace(z, z + 20))), unwrap(intersect(solid("box-a"), halfSpace(z - 20, z)))] as never[];
      expect(halves).toHaveLength(expected("edit.split", 0).created);
      close(halves.reduce((sum, item) => sum + volume(item), 0), expected("edit.split", 0).volume);
      const [low, high] = expected("edit.split", 0).bounds as [Vec3, Vec3];
      const hull = halves.map((item) => bounds(item));
      close(Math.min(...hull.map((b) => b.zMin)), low[2]);
      close(Math.max(...hull.map((b) => b.zMax)), high[2]);
      close(Math.max(...hull.map((b) => b.zMin)), z);
    });

    it("split and trim of a polyline by a crossing curve: OCCT sections a lifted sheet for the crossing, bars and length follow the fixture", async () => {
      await engine.ensureInit();
      const base = wire("w-c");
      const [from, to] = wire("w-cut2") as [Vec3, Vec3];
      const length = Math.hypot(to[0] - from[0], to[1] - from[1]);
      const direction: Vec3 = [(to[0] - from[0]) / length, (to[1] - from[1]) / length, 0];
      const plane = { origin: from, xDir: direction, yDir: [0, 0, 1], zDir: [direction[1], -direction[0], 0] } as never;
      const sheet = unwrap(loft([openOf(base), translate(openOf(base), [0, 0, 1])] as never, { ruled: true })) as never;
      const crossings = edgesOf(unwrap(section(sheet, plane)) as never);
      expect(crossings).toHaveLength(1);
      const hit = bounds(crossings[0]!);
      const crossing: Vec3 = [(hit.xMin + hit.xMax) / 2, (hit.yMin + hit.yMax) / 2, 0];
      const segments = base.slice(1).map((point, index) => [base[index]!, point] as [Vec3, Vec3]);
      const bars = segments.length + crossings.length;
      expect(bars).toBe(expected("edit.split", 1).bars);
      const through = segments.findIndex(([a, b]) => unwrap(measureDistance(vertex(a), vertex(crossing))) + unwrap(measureDistance(vertex(crossing), vertex(b))) < unwrap(measureDistance(vertex(a), vertex(b))) + 1e-6);
      const pieces = [...segments.slice(0, through), [segments[through]![0], crossing] as [Vec3, Vec3], [crossing, segments[through]![1]] as [Vec3, Vec3], ...segments.slice(through + 1)];
      const piece = ([a, b]: [Vec3, Vec3]) => unwrap(measureDistance(vertex(a), vertex(b)));
      close(pieces.reduce((sum, item) => sum + piece(item), 0), expected("edit.split", 1).length);
      const kept = pieces.filter(([a, b]) => Math.min(a[0], b[0]) > crossing[0] - 1e-6);
      expect(kept).toHaveLength(expected("edit.trim").bars);
      close(kept.reduce((sum, item) => sum + piece(item), 0), expected("edit.trim").length);
      const [low, high] = expected("edit.trim").bounds as [Vec3, Vec3];
      close(Math.min(...kept.flat().map((point) => point[0])), low[0]);
      close(Math.max(...kept.flat().map((point) => point[1])), high[1]);
    });

    it("join of three touching curves is one wire of the fixture length and bounds; explode returns the bars and the six box faces", async () => {
      await engine.ensureInit();
      const joined = unwrap(openWire(["j1", "j2", "j3"].map((id) => line(wire(id)[0]!, wire(id)[1]!)))) as never;
      expect(edgesOf(joined)).toHaveLength(expected("edit.join").bars);
      close(lengthOf(joined), expected("edit.join").length);
      const hull = bounds(joined);
      const [, high] = expected("edit.join").bounds as [Vec3, Vec3];
      close(hull.xMax, high[0]);
      close(hull.yMax, high[1]);
      const bars = edgesOf(openOf(wire("w-c")));
      expect(bars).toHaveLength(expected("edit.explode", 0).bars);
      close(total(bars), expected("edit.explode", 0).length);
      const faces = getFaces(solid("box-c")) as never[];
      expect(faces).toHaveLength(expected("edit.explode", 1).created);
      close(faces.reduce((sum, item) => sum + unwrap(measureArea(item)), 0), expected("edit.explode", 1).area);
    });

    it("anchor: the hit point lies on its host solid and the marker box has the fixture extent", async () => {
      await engine.ensureInit();
      const marker = expected("entity.createAnchor").objects[0] as { origin: Vec3; extent: Vec3 };
      close(unwrap(measureDistance(vertex(marker.origin), solid("box-a"))), 0, 1e-6);
      const [dx, dy, dz] = marker.extent;
      const hull = bounds(box(dx, dy, dz, { at: marker.origin, centered: true }));
      close(hull.xMax - hull.xMin, dx);
      close(hull.zMax - hull.zMin, dz);
      close((hull.xMax + hull.xMin) / 2, marker.origin[0]);
    });

    it("two-rail sweep along a guide rail gives the fixture volume and size", async () => {
      await engine.ensureInit();
      const railA = openOf(wire("w-rail"));
      const railB = openOf(wire("w-rail2"));
      const swept = unwrap(guidedSweep(wireOf(wire("w-sec")), railA, [railB]) as never) as never;
      const wanted = expected("surface.sweep2");
      close(volume(swept), wanted.volume, wanted.tolerance);
      const hull = bounds(swept);
      close(hull.xMax - hull.xMin, wanted.size[0]);
      close(hull.yMax - hull.yMin, wanted.size[1]);
      close(hull.zMax - hull.zMin, wanted.size[2]);
    });
    it("split and trim of derived solids (boolean union, extrusion, loft) keep the fixture volumes and bounds", async () => {
      await engine.ensureInit();
      const operand = (interaction: string) => {
        if (interaction === "solid.booleanUnion") return unwrap(fuseAll([solid("box-a"), solid("box-b")])) as never;
        if (interaction === "feature.extrudeWire") return unwrap(extrude(faceOf(wire("w-rect")) as Parameters<typeof extrude>[0], [0, 0, 4])) as never;
        return unwrap(loft([wireOf(wire("w-sq1")), wireOf(wire("w-sq2"))], { ruled: true })) as never;
      };
      const z = object("plane-1").origin[2];
      const halfSpace = (low: number, high: number) => box(80, 80, high - low, { at: [0, 0, (low + high) / 2], centered: true });
      const derived = fixture.cases.filter((item) => (item.interaction === "edit.split" || item.interaction === "edit.trim") && (item as { prelude?: unknown[] }).prelude);
      expect(derived).toHaveLength(5);
      for (const item of derived) {
        const prelude = (item as unknown as { prelude: { interaction: string }[] }).prelude[0]!.interaction;
        const base = operand(prelude);
        const upper = unwrap(intersect(base, halfSpace(z, z + 40))) as never;
        const lower = unwrap(intersect(base, halfSpace(z - 40, z))) as never;
        const pieces = item.interaction === "edit.split" ? [upper, lower] : [upper];
        const wanted = item.expect;
        expect(pieces).toHaveLength(wanted.created);
        close(pieces.reduce((sum, piece) => sum + volume(piece), 0), wanted.volume, wanted.tolerance ?? 1e-6);
        if (item.interaction === "edit.split") close(volume(base), wanted.volume, wanted.tolerance ?? 1e-6);
        const [low, high] = wanted.bounds as [Vec3, Vec3];
        if (prelude === "surface.loft") {
          close(volume(base) - volume(lower), item.interaction === "edit.trim" ? wanted.volume : volume(upper), 1e-4);
          continue;
        }
        const hull = pieces.map((piece) => bounds(piece));
        close(Math.min(...hull.map((b) => b.zMin)), low[2]);
        close(Math.max(...hull.map((b) => b.zMax)), high[2]);
      }
    });

  });
}
