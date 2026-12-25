/** 🎚️ Render quality of a world canvas: the levels a person chooses from, what each draws, the frame-time adaptation of `auto` and the persisted choice of this device.
 *
 * 🌘️ Ambient occlusion is drawn on `high`, and on `auto` only once a moving camera has measured frames to spare. */
import type { StoragePort } from "@semio-tech/framework";

export const WORLD3D_QUALITY_LEVELS = ["auto", "low", "medium", "high"] as const;
export type World3dQualityLevelV1 = (typeof WORLD3D_QUALITY_LEVELS)[number];
export type World3dQualityTierV1 = Exclude<World3dQualityLevelV1, "auto">;

export type World3dQualityProfileV1 = {
  readonly dpr: number | [number, number];
  readonly shadows: boolean;
  readonly edges: boolean;
  readonly ambientOcclusion: boolean;
  readonly shadowMapSize: number;
};

const TIERS: readonly World3dQualityTierV1[] = ["low", "medium", "high"];
const PROFILES: Record<World3dQualityTierV1, World3dQualityProfileV1> = {
  low: { dpr: [1, 1], shadows: false, edges: false, ambientOcclusion: false, shadowMapSize: 1024 },
  medium: { dpr: [1, 1.5], shadows: true, edges: true, ambientOcclusion: false, shadowMapSize: 1024 },
  high: { dpr: [1, 2], shadows: true, edges: true, ambientOcclusion: true, shadowMapSize: 2048 },
};

/** 🖼️ What to draw: a chosen level as it is, `auto` at its measured tier with fewer pixels while the camera moves. */
export function world3dQualityProfileV1(level: World3dQualityLevelV1, tier: World3dQualityTierV1, navigating: boolean, headroom = false): World3dQualityProfileV1 {
  if (level !== "auto") return PROFILES[level];
  const profile = { ...PROFILES[tier], ambientOcclusion: PROFILES[tier].ambientOcclusion && headroom };
  return navigating ? { ...profile, dpr: tier === "low" ? 0.75 : 1 } : profile;
}

export type World3dFrameMonitorV1 = {
  readonly tier: World3dQualityTierV1;
  readonly ceiling: World3dQualityTierV1;
  readonly raised: boolean;
  readonly samples: readonly number[];
  readonly fastWindows: number;
  readonly headroom: boolean;
};

const WINDOW = 20;
const SLOW_MS = 33;
const FAST_MS = 18;
const IDLE_MS = 250;
const FAST_WINDOWS_TO_RAISE = 3;

export const world3dFrameMonitorV1 = (): World3dFrameMonitorV1 => ({ tier: "high", ceiling: "high", raised: false, samples: [], fastWindows: 0, headroom: false });

/** ⏱️ Takes one frame interval of a moving camera: a slow window steps the tier down, a run of fast ones up, and a tier that failed after being raised to is not tried again. */
export function world3dFrameSampleV1(monitor: World3dFrameMonitorV1, ms: number): World3dFrameMonitorV1 {
  if (!(ms > 0) || ms > IDLE_MS) return monitor;
  const samples = [...monitor.samples, ms];
  if (samples.length < WINDOW) return { ...monitor, samples };
  const median = samples.sort((a, b) => a - b)[WINDOW >> 1]!;
  const at = TIERS.indexOf(monitor.tier);
  if (median > SLOW_MS) {
    const tier = TIERS[Math.max(0, at - 1)]!;
    return { tier, ceiling: monitor.raised ? tier : monitor.ceiling, raised: false, samples: [], fastWindows: 0, headroom: false };
  }
  const headroom = median < FAST_MS;
  const fastWindows = headroom ? monitor.fastWindows + 1 : 0;
  if (fastWindows >= FAST_WINDOWS_TO_RAISE && at < TIERS.indexOf(monitor.ceiling)) return { ...monitor, tier: TIERS[at + 1]!, raised: true, samples: [], fastWindows: 0, headroom: false };
  return { ...monitor, samples: [], fastWindows, headroom };
}

export const WORLD3D_QUALITY_STORAGE_KEY = "semio.world3d.render-quality";
const listeners = new Set<() => void>();

export function readWorld3dQualityV1(storage: StoragePort): World3dQualityLevelV1 {
  const stored = storage.get(WORLD3D_QUALITY_STORAGE_KEY);
  return WORLD3D_QUALITY_LEVELS.find((level) => level === stored) ?? "auto";
}

/** 📣️ Hears every choice made in this page: windows may hold different ports over one store. */
export function subscribeWorld3dQualityV1(listener: () => void): () => void {
  listeners.add(listener);
  return () => void listeners.delete(listener);
}

export function writeWorld3dQualityV1(storage: StoragePort, level: World3dQualityLevelV1): void {
  storage.set(WORLD3D_QUALITY_STORAGE_KEY, level);
  for (const listener of listeners) listener();
}
