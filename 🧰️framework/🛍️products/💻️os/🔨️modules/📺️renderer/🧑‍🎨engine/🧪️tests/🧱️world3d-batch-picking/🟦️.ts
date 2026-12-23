/** 🧱️ three.js as the oracle of the wgpu instance batch fixture: the same instances, rays, rectangles and highlight sets. */
import { BoxGeometry, InstancedMesh, Matrix4, MeshBasicMaterial, Quaternion, Raycaster, Vector3 } from "three";
import { describe, expect, it } from "vitest";
import fixture from "../../../../♾️infinite/🌍️world/🗃️model/🧪️tests/🧫️fixtures/🧱️instance-batch.json";

const ids = fixture.instances.map((row) => row.id);
const matrices = fixture.instances.map((row) => new Matrix4().compose(new Vector3().fromArray(row.position), new Quaternion().fromArray(row.rotation), new Vector3().fromArray(row.scale)));
const geometry = new BoxGeometry(1, 1, 1).translate(0.5, 0.5, 0.5);
const mesh = new InstancedMesh(geometry, new MeshBasicMaterial(), matrices.length);
matrices.forEach((matrix, index) => mesh.setMatrixAt(index, matrix));

describe("instance batch", () => {
  it("picks the instance and distance the fixture states", () => {
    for (const ray of fixture.rays) {
      const caster = new Raycaster(new Vector3().fromArray(ray.origin), new Vector3().fromArray(ray.direction));
      const hit = caster.intersectObject(mesh)[0];
      expect(hit === undefined ? null : ids[hit.instanceId!]).toBe(ray.hit);
      if (hit !== undefined) expect(hit.distance).toBeCloseTo(ray.distance!, 4);
    }
  });

  it("holds the fixture's marquee sets by projected centre", () => {
    const viewProjection = new Matrix4().fromArray(fixture.viewProjection);
    const [left, top, width, height] = fixture.viewport;
    for (const marquee of fixture.marquees) {
      const [x0, y0, x1, y1] = marquee.rectangle;
      const inside = ids.filter((_, index) => {
        const centre = new Vector3().fromArray(fixture.mesh.centre).applyMatrix4(matrices[index]).applyMatrix4(viewProjection);
        const x = left! + ((centre.x + 1) / 2) * width!;
        const y = top! + ((1 - centre.y) / 2) * height!;
        return x >= x0! && x <= x1! && y >= y0! && y <= y1!;
      });
      expect(inside).toEqual(marquee.inside);
    }
  });

  it("changes exactly the fixture's indices per highlight set", () => {
    let held = new Set<string>();
    for (const mark of fixture.marks) {
      const next = new Set(mark.ids);
      expect(ids.map((id, index) => (held.has(id) !== next.has(id) ? index : -1)).filter((index) => index >= 0)).toEqual(mark.changed);
      held = next;
    }
  });
});
