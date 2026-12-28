/** 📷️ The camera controls shared by model views and their addresses. */
export const CAMERA_PRESETS = ["elevation", "front", "plan", "axonometric", "perspective"] as const;
export type CameraPresetName = (typeof CAMERA_PRESETS)[number];
export const DEFAULT_CAMERA: CameraPresetName = "perspective";

/** 🔭️ Whether an address names a supported camera preset. */
export const isCameraPreset = (value: string | null | undefined): value is CameraPresetName => (CAMERA_PRESETS as readonly string[]).includes(value ?? "");
