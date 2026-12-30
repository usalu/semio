/** 👁️ A house outlook uses the given eye and forward direction in the native rig. */
import assert from "node:assert/strict";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { Color, Matrix3, Matrix4, PerspectiveCamera, Raycaster, Vector2, Vector3 } from "three";
import { basisOf, projectionMatrix, rayOf } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/📷️camera/🟦️.ts";
import { cameraAtOutlook, type OutlookPose } from "../../🎯️targets/⚛️react/🔨️modules/🧊️spatial/📷️camera/🟦️.ts";

import { getHouseSite, houseViewVector } from "../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import profiles from "../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🔣️.json";

import { houseLighting, houseSun } from "../../🔨️modules/🌍️climate/☀️solar/🟦️.ts";

const points: readonly OutlookPose[] = Object.keys(profiles).map((id) => {
  const site = getHouseSite(id);
  assert.ok(site && site.outlook);
  return { ...site.outlook, heading: houseViewVector(site) };
});
const cameraPoints: readonly OutlookPose[] = [...points, { eye: [3, 10, 4], heading: [0, -1], depressionDeg: 25, verticalFovDeg: 60 }];
const round = (point: readonly number[]) => point.map((n) => Math.round(n * 1e6) / 1e6 + 0);

const skySamples = [[-18, 0], [-9, 0], [-3, 0], [8, 0], [22, 1], [22, 0.5]] as const;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "outlook-address": {
      subject: async () => {
        const { viewerFromParams, viewerToParams } = await import("../../🎯️targets/⚛️react/🔨️modules/🗺️routing/🟦️.ts");
        const selected = viewerFromParams(new URLSearchParams("vp=model&look=site&cam=front"));
        assert.equal(selected.siteOutlook, true);
        const outlook = viewerToParams(selected);
        const plan = viewerToParams({ ...selected, siteOutlook: false, camera: "plan" });
        return { projection: [[outlook.get("cam"), outlook.get("look")], [plan.get("cam"), plan.get("look")]] };
      },
      oracle: () => ({ projection: [["front", "site"], ["plan", null]] }),
    },
    "outlook-solar-frame": {
      subject: () => ({ projection: points.map((outlook, index) => {
        const site = getHouseSite(Object.keys(profiles)[index]!);
        assert.ok(site && outlook);
        const sun = houseSun(site, { year: 2028, month: 6, day: 21, hour: 13 });
        assert.ok(sun);
        return round(houseLighting(sun, 0).direction);
      }) }),
      oracle: () => ({ projection: Object.keys(profiles).map((id) => {
        const site = getHouseSite(id);
        assert.ok(site);
        const sun = houseSun(site, { year: 2028, month: 6, day: 21, hour: 13 });
        assert.ok(sun);
        const neutralAxes = new Matrix3().set(0, 0, 1, 0, 1, 0, 1, 0, 0);
        return round(new Vector3(...sun.direction).applyMatrix3(neutralAxes).toArray());
      }) }),
    },
    "outlook-sky": {
      subject: () => ({ projection: skySamples.map(([elevation, cloud]) => round(houseLighting({ elevation, direction: [0, 1, 0] }, cloud).sky)) }),
      oracle: () => {
        const night = new Color(0.055, 0.075, 0.13), dusk = new Color(0.58, 0.51, 0.57);
        const day = new Color(0.76, 0.85, 0.91), overcast = new Color(0.76, 0.79, 0.82);
        return { projection: [night, night.clone().lerp(dusk, 0.5), dusk, day, overcast, day.clone().lerp(overcast, 0.5)].map((color) => round(color.toArray())) };
      },
    },
    "outlook-camera": {
      subject: () => ({ projection: cameraPoints.map((outlook) => {
        const camera = cameraAtOutlook(outlook, 30);
        assert.equal(camera.projection, "perspective");
        assert.equal(camera.extent, 30);
        const { eye } = basisOf(camera);
        const rays = [0, -1, 1].map((y) => round(rayOf(camera, 1.5, 0, y).direction));
        const depth = new Vector3(0, 0, -0.1).applyMatrix4(new Matrix4().fromArray(projectionMatrix(camera, 1.5))).z;
        return [round(eye), rays, round([depth])];
      }) }),
      oracle: () => ({ projection: cameraPoints.map(({ eye, heading: [x, z], depressionDeg = 0, verticalFovDeg = 40 }) => {
        const camera = new PerspectiveCamera(verticalFovDeg, 1.5, 0.1, 64);
        camera.position.set(eye[2], eye[1], eye[0]);
        camera.lookAt(new Vector3(eye[2] + z, eye[1] - Math.tan(depressionDeg * Math.PI / 180), eye[0] + x));
        camera.updateMatrixWorld(true);
        const caster = new Raycaster();
        const rays = [0, -1, 1].map((y) => {
          caster.setFromCamera(new Vector2(0, y), camera);
          return round(caster.ray.direction.toArray());
        });
        const depth = new Vector3(0, 0, -0.1).applyMatrix4(camera.projectionMatrix).z;
        return [round(caster.ray.origin.toArray()), rays, round([depth])];
      }) }),
    },
  },
});
