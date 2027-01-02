/** ✂️ The cut outline lies on the plane and matches the box three.js would cut; wide edges get their segment ends; hidden edges show only when see-through. */
import fixture from "./section-instances.json";
import { describe, expect, it } from "vitest";
import { BoxGeometry, InstancedMesh, Line3, Matrix4, Mesh, MeshBasicMaterial, Plane, Vector3 } from "three";
import { advanceWorld3dSectionOutline, world3dSectionCapExpression, world3dSectionOutline, world3dSectionOutlineSignature, world3dSectionOutlineWork } from "../../📏️modelling/🟦️.tsx";
import { world3dFaceHandles, world3dSegmentPoints } from "../../🧱️instance-layers/🧊️instance-node/🟦️.tsx";
import { world3dComponentOccluded } from "../../🔗️instance-selection/🟦️.ts";
import { worldShadingShowsHiddenEdgesV1 } from "../../🔭️scene-schema/🟦️.ts";

describe("section outline", () => {
  it("bounds work per advance and permits a superseding job", () => {
    const solid = new Mesh(new BoxGeometry(2, 4, 6));
    const firstPlane = new Plane(new Vector3(0, 0, 1), 0);
    const nextPlane = new Plane(new Vector3(0, 0, 1), -1);
    const first = world3dSectionOutlineWork([solid], firstPlane);
    expect(advanceWorld3dSectionOutline(first, 1)).toBeUndefined();
    const next = world3dSectionOutlineWork([solid], nextPlane);
    let actual: Float32Array | undefined;
    let advances = 0;
    while (actual === undefined) {
      actual = advanceWorld3dSectionOutline(next, 2);
      advances++;
    }
    expect(advances).toBeGreaterThan(1);
    expect(actual).toEqual(world3dSectionOutline([solid], nextPlane));
    first.return(new Float32Array());
    expect(first.next().done).toBe(true);
  });

  it("reuses completed position bounds across cuts and refreshes edited positions", () => {
    const { size, segments, firstHeight, secondHeight, editedZ, partialBudget } = fixture.boundsReuse;
    const geometry = new BoxGeometry(...size as [number, number, number], segments, segments, segments);
    const solid = new Mesh(geometry, new MeshBasicMaterial());
    const twin = new Mesh(geometry, new MeshBasicMaterial());
    const position = geometry.getAttribute("position");
    let reads = 0;
    const getX = position.getX.bind(position);
    position.getX = (index) => { reads++; return getX(index); };
    const plane = (height: number) => new Plane(new Vector3(0, 0, 1), -height);
    try {
      const canceled = world3dSectionOutlineWork([solid], plane(firstHeight));
      expect(advanceWorld3dSectionOutline(canceled, partialBudget)).toBeUndefined();
      expect(reads).toBeGreaterThan(0);
      expect(reads).toBeLessThan(position.count);
      canceled.return(new Float32Array());

      reads = 0;
      expect(world3dSectionOutline([solid, twin], plane(firstHeight))).toHaveLength(0);
      expect(reads).toBe(position.count);
      reads = 0;
      expect(world3dSectionOutline([twin, solid], plane(secondHeight))).toHaveLength(0);
      expect(reads).toBe(0);

      position.setZ(0, editedZ);
      position.needsUpdate = true;
      const updated = world3dSectionOutline([solid], plane(secondHeight));
      expect(reads).toBeGreaterThan(position.count);
      expect(updated.length).toBeGreaterThan(0);
      for (let at = 2; at < updated.length; at += 3) expect(updated[at]).toBeCloseTo(secondHeight, 6);
    } finally {
      geometry.dispose();
      solid.material.dispose();
      twin.material.dispose();
    }
  });

  it("runs around a cut box on the plane", () => {
    const solid = new Mesh(new BoxGeometry(2, 4, 6));
    solid.position.set(1, 0, 0);
    const plane = new Plane(new Vector3(0, 0, -1), 1);
    const points = world3dSectionOutline([solid], plane);
    let length = 0;
    const seen = { x: [Infinity, -Infinity], y: [Infinity, -Infinity] };
    for (let at = 0; at < points.length; at += 6) {
      const a = new Vector3().fromArray(points, at);
      const b = new Vector3().fromArray(points, at + 3);
      length += a.distanceTo(b);
      for (const end of [a, b]) {
        expect(plane.distanceToPoint(end)).toBeCloseTo(0, 6);
        seen.x = [Math.min(seen.x[0]!, end.x), Math.max(seen.x[1]!, end.x)];
        seen.y = [Math.min(seen.y[0]!, end.y), Math.max(seen.y[1]!, end.y)];
      }
    }
    expect(length).toBeCloseTo(12, 6);
    expect(seen).toEqual({ x: [0, 2], y: [-2, 2] });
  });


  it("cuts only active transformed instances, matching Three plane intersections", () => {
    const geometry = new BoxGeometry(...fixture.box as [number, number, number]);
    const batch = new InstancedMesh(geometry, undefined, fixture.instances.length);
    batch.position.fromArray(fixture.parent);
    fixture.instances.forEach((offset, i) => batch.setMatrixAt(i, new Matrix4().makeTranslation(...offset as [number, number, number])));
    batch.count = fixture.count;
    const plane = new Plane(new Vector3().fromArray(fixture.plane.normal), fixture.plane.constant);
    const actual = world3dSectionOutline([batch], plane);
    const expected: number[] = [];
    batch.updateWorldMatrix(true, false);
    const matrix = new Matrix4();
    const position = geometry.getAttribute("position");
    const index = geometry.index!;
    for (let instance = 0; instance < batch.count; instance++) {
      batch.getMatrixAt(instance, matrix);
      matrix.premultiply(batch.matrixWorld);
      for (let i = 0; i < index.count; i += 3) {
        const vertices = [0, 1, 2].map((n) => new Vector3().fromBufferAttribute(position, index.getX(i + n)).applyMatrix4(matrix));
        const hits = vertices.flatMap((v, n) => {
          const hit = plane.intersectLine(new Line3(v, vertices[(n + 1) % 3]!), new Vector3());
          return hit ? [hit.x, hit.y, hit.z] : [];
        });
        if (hits.length === 6) expected.push(...hits);
      }
    }
    expect(expected.length).toBeGreaterThan(0);
    expect(actual).toEqual(Float32Array.from(expected));
    batch.count = 0;
    expect(world3dSectionOutline([batch], plane)).toHaveLength(0);
  });

  it("invalidates the outline for instance and geometry changes", () => {
    const geometry = new BoxGeometry(2, 2, 2);
    const batch = new InstancedMesh(geometry, undefined, 2);
    const plane = new Plane(new Vector3(0, 0, 1), -0.5);
    const signature = () => world3dSectionOutlineSignature([batch], plane);
    let previous = signature();
    batch.setMatrixAt(0, new Matrix4().makeTranslation(3, 0, 0));
    batch.instanceMatrix.needsUpdate = true;
    expect(signature()).not.toBe(previous);
    previous = signature();
    batch.count = 1;
    expect(signature()).not.toBe(previous);
    previous = signature();
    geometry.getAttribute("position").needsUpdate = true;
    expect(signature()).not.toBe(previous);
    previous = signature();
    geometry.index!.needsUpdate = true;
    expect(signature()).not.toBe(previous);
    previous = signature();
    geometry.setDrawRange(0, 3);
    expect(signature()).not.toBe(previous);
    expect(world3dSectionOutline([batch], plane).length).toBeLessThanOrEqual(6);
  });

  it("is empty when the plane misses", () => {
    expect(world3dSectionOutline([new Mesh(new BoxGeometry(1, 1, 1))], new Plane(new Vector3(0, 0, 1), -5))).toHaveLength(0);
  });

  it("paints a neutral cap as poché and keeps another tone", () => {
    expect(world3dSectionCapExpression("neutral")).toContain("--foreground");
    expect(world3dSectionCapExpression("neutral")).toContain("--panel");
    expect(world3dSectionCapExpression("primary")).not.toContain("--panel");
  });
});

describe("edges", () => {
  it("takes two ends per segment", () => {
    expect(world3dSegmentPoints(new Float32Array([0, 0, 0, 1, 0, 0, 1, 1, 0, 1, 2, 0]))).toEqual([[0, 0, 0], [1, 0, 0], [1, 1, 0], [1, 2, 0]]);
  });

  it("shows hidden edges only in the see-through modes", () => {
    expect(["shaded", "shadedEdges", null, undefined].map(worldShadingShowsHiddenEdgesV1)).toEqual([false, false, false, false]);
    expect(["xray", "wireframe"].map(worldShadingShowsHiddenEdgesV1)).toEqual([true, true]);
  });
});

describe("component picking through faces", () => {
  const solid = { userData: { world3dSolid: true } };
  const line = { userData: {} };

  it("lets the event pass a face that takes nothing", () => {
    expect(world3dFaceHandles({ edge: true, exclusive: true }, false, 0, [4])).toBe(false);
    expect(world3dFaceHandles({ face: true, exclusive: true }, false, 0, [4])).toBe(true);
    expect(world3dFaceHandles({ face: true, exclusive: true }, false, null, [4])).toBe(false);
    expect(world3dFaceHandles({}, true, null, undefined)).toBe(true);
  });

  it("refuses an edge hidden behind a surface and takes one on it", () => {
    expect(world3dComponentOccluded([{ distance: 8, object: solid }, { distance: 10, object: line }], 10)).toBe(true);
    expect(world3dComponentOccluded([{ distance: 9.9, object: solid }, { distance: 10, object: line }], 10)).toBe(false);
    expect(world3dComponentOccluded([{ distance: 8, object: line }], 10)).toBe(false);
  });
});
