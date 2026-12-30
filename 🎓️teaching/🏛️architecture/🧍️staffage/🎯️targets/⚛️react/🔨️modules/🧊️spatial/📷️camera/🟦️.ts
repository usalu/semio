/** 📷️ The camera controls shared by model views and their addresses. */
import type { CameraState } from "../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/📷️camera/🟦️.ts";

import { toNeutral } from "../../../../../🔨️modules/🧊️volume/🧭️frame/🟦️.ts";

export const CAMERA_PRESETS = ["elevation", "front", "plan", "axonometric", "perspective"] as const;
export type CameraPresetName = (typeof CAMERA_PRESETS)[number];
export const DEFAULT_CAMERA: CameraPresetName = "perspective";

/** 🔭️ Whether an address names a supported camera preset. */
export const isCameraPreset = (value: string | null | undefined): value is CameraPresetName => (CAMERA_PRESETS as readonly string[]).includes(value ?? "");

/** 👁️ An eye and horizontal direction authored in the staffage coordinate system. */
export type OutlookPose = { readonly eye: readonly [number, number, number]; readonly heading: readonly [number, number]; readonly depressionDeg?: number; readonly verticalFovDeg?: number };

/** 🔭️ An eye-level perspective whose center ray follows the authored outlook. */
export function cameraAtOutlook({ eye, heading, depressionDeg = 0, verticalFovDeg = 40 }: OutlookPose, extent: number): CameraState {
  const [ex, ey, ez] = toNeutral(eye);
  const [x, , z] = toNeutral([heading[0], 0, heading[1]]);
  const distance = 4;
  const yaw = Math.atan2(-x, -z);
  const pitch = depressionDeg * Math.PI / 180;
  const depth = distance * Math.cos(pitch);
  return {
    projection: "perspective",
    target: [ex - depth * Math.sin(yaw), ey - distance * Math.sin(pitch), ez - depth * Math.cos(yaw)],
    yaw,
    pitch,
    distance,
    fovY: verticalFovDeg * Math.PI / 180,
    orthoHeight: 2,
    extent,
    near: 0.1,
  };
}
