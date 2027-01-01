/** ☀️ World lighting laws over `🧫️fixtures/☀️lighting.json`, with three.js as the oracle for the sun direction, the shadow camera and the absence of tone mapping. */
import { describe, expect, it } from "vitest";
import { DirectionalLight, NoToneMapping, Vector3 } from "three";
import fixture from "../../🧫️fixtures/☀️lighting.json" with { type: "json" };
import { applyWorld3dShadowFrustumV1, WORLD3D_TONE_MAPPING_NONE, world3dGroundDatumV1, world3dLightRigV1, world3dSceneBoundsV1, world3dSceneCastsV1, world3dShadowFrustumV1, type World3dLightRigV1 } from "../../☀️lighting/🟦️.ts";

type Bounds = [[number, number, number], [number, number, number]];
const bounds = fixture.bounds as Bounds;
const corners = ([low, high]: Bounds) => [0, 1, 2, 3, 4, 5, 6, 7].map((bit) => new Vector3(bit & 1 ? high[0] : low[0], bit & 2 ? high[1] : low[1], bit & 4 ? high[2] : low[2]));
const threeDirection = (azimuth: number, elevation: number) => new Vector3(1, 0, 0).applyAxisAngle(new Vector3(0, 1, 0), (-elevation * Math.PI) / 180).applyAxisAngle(new Vector3(0, 0, 1), (azimuth * Math.PI) / 180);
/** Outgoing share of the albedo on a face with `normal`, after three.js's Lambert model. */
const exposure = (rig: World3dLightRigV1, normal: Vector3) => {
  const directional = [...(rig.key ? [rig.key] : []), ...rig.fills].reduce((sum, light) => sum + light.intensity * Math.max(0, normal.dot(new Vector3(...light.direction))), 0);
  return (rig.ambient.intensity + rig.hemisphere.intensity * (0.5 * normal.z + 0.5) + directional) / Math.PI;
};
const sphere = Array.from({ length: 2000 }, (_, at) => {
  const z = 1 - (2 * (at + 0.5)) / 2000;
  return new Vector3(Math.cos(at * 2.39996) * Math.sqrt(1 - z * z), Math.sin(at * 2.39996) * Math.sqrt(1 - z * z), z);
});

describe("☀️ world 3d lighting", () => {
  it("points the key light where the sun's azimuth and elevation say", () => {
    for (const [azimuth, elevation] of fixture.directions as [number, number][]) {
      const rig = world3dLightRigV1({ sun: { enabled: true, azimuth, elevation } });
      expect(new Vector3(...rig.key!.direction).distanceTo(threeDirection(azimuth, elevation))).toBeLessThan(1e-6);
    }
  });

  it("casts a soft default shadow with the sun off, and none when shadows are switched off or the sun has set", () => {
    const off = world3dLightRigV1({ sun: { enabled: false } });
    const on = world3dLightRigV1({ sun: fixture.sunOn });
    expect(world3dLightRigV1(null)).toEqual(off);
    expect(off.key).not.toBeNull();
    expect(off.shadow.enabled).toBe(true);
    expect(off.shadow.opacity).toBeLessThan(on.shadow.opacity);
    expect(off.shadow.radius).toBeGreaterThan(on.shadow.radius);
    expect(world3dLightRigV1({ shadow: { enabled: false } }).shadow.enabled).toBe(false);
    const night = world3dLightRigV1({ sun: { enabled: true, elevation: -5 } });
    expect([night.key, night.shadow.enabled]).toEqual([null, false]);
  });

  it("keeps authored colours: no tone mapping and no face lit past its albedo", () => {
    expect(WORLD3D_TONE_MAPPING_NONE).toBe(NoToneMapping);
    const rigs = [world3dLightRigV1(null), ...(fixture.directions as [number, number][]).map(([azimuth, elevation]) => world3dLightRigV1({ sun: { enabled: true, azimuth, elevation } }))];
    for (const rig of rigs) {
      expect(Math.max(...sphere.map((normal) => exposure(rig, normal)))).toBeLessThanOrEqual(1.02);
      expect(Math.min(...sphere.map((normal) => exposure(rig, normal)))).toBeGreaterThan(0.25);
    }
    const lit = exposure(rigs[0]!, new Vector3(...rigs[0]!.key!.direction));
    expect(lit).toBeGreaterThan(0.85);
  });

  it("puts the ground on the datum of the scene", () => {
    for (const name of ["bounds", "basement", "floating"] as const) expect(world3dGroundDatumV1(fixture[name] as Bounds)).toBe(fixture.datums[name]);
    expect(world3dGroundDatumV1(null)).toBe(0);
  });

  it("fits the shadow camera to the scene: three.js sees every caster and every shadow on the ground", () => {
    for (const name of ["bounds", "basement", "floating"] as const) {
      const box = fixture[name] as Bounds;
      for (const [azimuth, elevation] of fixture.directions as [number, number][]) {
        const direction = world3dLightRigV1({ sun: { enabled: true, azimuth, elevation } }).key!.direction;
        const datum = world3dGroundDatumV1(box);
        const frustum = world3dShadowFrustumV1(box, direction, datum);
        const light = new DirectionalLight();
        applyWorld3dShadowFrustumV1(light, frustum, { mapSize: 1024, radius: 4, opacity: 1 });
        light.shadow.updateMatrices(light);
        const d = new Vector3(...direction);
        const slope = Math.max(d.z, Math.sin((5 * Math.PI) / 180));
        const shadows = corners(box).filter((corner) => corner.z > datum).map((corner) => corner.clone().addScaledVector(d, -(corner.z - datum) / slope));
        for (const point of [...corners(box), ...shadows]) {
          const ndc = point.clone().project(light.shadow.camera);
          for (const value of [ndc.x, ndc.y, ndc.z]) expect(Math.abs(value)).toBeLessThanOrEqual(1);
        }
        const widest = Math.max(...corners(box).map((corner) => corner.distanceTo(corners(box)[0]!)));
        expect(frustum.right - frustum.left).toBeLessThanOrEqual(widest * 1.1);
        expect(frustum.top - frustum.bottom).toBeLessThanOrEqual(widest * 1.1);
      }
    }
  });

  it("applies saved shadow opacity and softness to the same Three.js light across viewport updates", () => {
    const light = new DirectionalLight();
    const frustum = world3dShadowFrustumV1(bounds, world3dLightRigV1(null).key!.direction, world3dGroundDatumV1(bounds));
    for (const setting of fixture.shadowAppearance) {
      const rig = world3dLightRigV1({ shadow: { enabled: true, opacity: setting.opacity, softness: setting.softness } });
      const controls = { mapSize: 1024, radius: rig.shadow.radius, opacity: rig.shadow.opacity };
      applyWorld3dShadowFrustumV1(light, frustum, controls);
      expect(light.shadow.intensity).toBe(setting.opacity);
      expect(light.shadow.radius).toBe(setting.radius);
    }
  });

  it("asks for a shadow ground only under surfaces", () => {
    const meshes = [{ id: "wire", data: { positions: [0, 0, 0, 1, 0, 0], normals: [], indices: [] } }, { id: "face", data: { positions: [0, 0, 0, 1, 0, 0, 0, 1, 0], normals: [], indices: [0, 1, 2] } }];
    expect(world3dSceneCastsV1([{ id: "a", meshId: "wire" }], meshes)).toBe(false);
    expect(world3dSceneCastsV1([{ id: "a", meshId: "face" }], meshes)).toBe(true);
    expect(world3dSceneCastsV1([{ id: "a", meshId: "face", provisional: true }], meshes)).toBe(false);
  });

  it("bounds the scene from its meshes, not from the instance origins", () => {
    const meshes = [{ id: "box", data: { positions: [0, 0, 0, 4, 3, 2], normals: [], indices: [] } }];
    expect(world3dSceneBoundsV1([{ id: "a", meshId: "box" }], meshes)).toEqual([[0, 0, 0], [4, 3, 2]]);
    expect(world3dSceneBoundsV1([{ id: "a", meshId: "box", provisional: true }], meshes)).toBeNull();
    expect(world3dSceneBoundsV1([{ id: "m", meshId: "url", position: [0, 0, 0] }], [{ id: "url", url: "/m.glb" }])).toEqual([[-10, -10, -10], [10, 10, 10]]);
  });
});
