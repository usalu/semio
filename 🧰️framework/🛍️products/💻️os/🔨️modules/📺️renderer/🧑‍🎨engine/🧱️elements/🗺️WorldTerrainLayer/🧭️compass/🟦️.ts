/** 🧭️ Compass headings and the named views of a Z-up terrain: north is +Y, headings run clockwise from it. */

export type TerrainViewId = "north-up" | "top" | "north" | "east" | "south" | "west";

export type TerrainVector = readonly [number, number, number];

export type TerrainPose = { readonly heading: number; readonly tilt: number; readonly distance: number; readonly target: TerrainVector };

export const TERRAIN_VIEW_CHORDS = {
  "north-up": { code: "KeyN", label: "Shift+N" },
  top: { code: "Digit3", label: "Shift+3" },
  north: { code: "Digit4", label: "Shift+4" },
  east: { code: "Digit5", label: "Shift+5" },
  south: { code: "Digit6", label: "Shift+6" },
  west: { code: "Digit7", label: "Shift+7" },
} as const satisfies Record<TerrainViewId, { code: string; label: string }>;

const viewsByCode = new Map<string, TerrainViewId>((Object.keys(TERRAIN_VIEW_CHORDS) as TerrainViewId[]).map(view => [TERRAIN_VIEW_CHORDS[view].code, view]));

const RADIANS = Math.PI / 180;
const TOP_TILT = 0.001 / RADIANS;
const SIDE_TILT = 65;
const SIDE_HEADINGS = { north: 0, east: 90, south: 180, west: 270 } as const;

export function terrainViewForChord({ code, shiftKey }: { code: string; shiftKey: boolean }): TerrainViewId | null {
  return shiftKey ? viewsByCode.get(code) ?? null : null;
}

const wrap = (degrees: number): number => ((degrees % 360) + 360) % 360;

/** 🧭️ Where the screen's upper edge points on the ground; `forward` and `up` of a camera agree on it from level to straight down. */
export function terrainHeadingDegrees(forward: TerrainVector, up: TerrainVector): number {
  return wrap(Math.atan2(forward[0] + up[0], forward[1] + up[1]) / RADIANS);
}

export function terrainPose(position: TerrainVector, target: TerrainVector): TerrainPose {
  const [x, y, z] = [target[0] - position[0], target[1] - position[1], target[2] - position[2]];
  const distance = Math.hypot(x, y, z) || 1;
  return { heading: wrap(Math.atan2(x, y) / RADIANS), tilt: Math.acos(Math.min(Math.max(-z / distance, -1), 1)) / RADIANS, distance, target };
}

export function terrainPosePosition({ heading, tilt, distance, target }: TerrainPose): TerrainVector {
  const level = distance * Math.sin(tilt * RADIANS);
  return [target[0] - level * Math.sin(heading * RADIANS), target[1] - level * Math.cos(heading * RADIANS), target[2] + distance * Math.cos(tilt * RADIANS)];
}

/** 🎯️ The pose a view asks for: the same target and distance; north up keeps the tilt. */
export function terrainViewPose(from: TerrainPose, view: TerrainViewId): TerrainPose {
  if (view === "north-up") return { ...from, heading: 0, tilt: Math.max(from.tilt, TOP_TILT) };
  if (view === "top") return { ...from, heading: 0, tilt: TOP_TILT };
  return { ...from, heading: SIDE_HEADINGS[view], tilt: SIDE_TILT };
}

/** ✈️ Turns the short way round while tilting. */
export function terrainFlightPose(from: TerrainPose, to: TerrainPose, share: number): TerrainPose {
  const turn = ((to.heading - from.heading + 540) % 360) - 180;
  return { heading: wrap(from.heading + turn * share), tilt: from.tilt + (to.tilt - from.tilt) * share, distance: from.distance + (to.distance - from.distance) * share, target: to.target };
}

export type TerrainCompassStore = ReturnType<typeof createTerrainCompassStore>;

export function createTerrainCompassStore() {
  let heading = 0;
  const listeners = new Set<() => void>();
  const pilots = new Set<(view: TerrainViewId) => void>();
  return {
    heading: (): number => heading,
    subscribe: (listener: () => void): (() => void) => {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
    turn: (next: number): void => {
      const rounded = wrap(Math.round(next));
      if (rounded === heading) return;
      heading = rounded;
      for (const listener of listeners) listener();
    },
    fly: (view: TerrainViewId): void => {
      for (const pilot of pilots) pilot(view);
    },
    pilot: (pilot: (view: TerrainViewId) => void): (() => void) => {
      pilots.add(pilot);
      return () => void pilots.delete(pilot);
    },
  };
}
