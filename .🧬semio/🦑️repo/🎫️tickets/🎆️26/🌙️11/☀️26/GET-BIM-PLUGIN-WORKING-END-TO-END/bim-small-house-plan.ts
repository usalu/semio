/** 📐️ The small house of the scenario `small-house` in numbers: what is drawn, what each step must add, and what the exported file must measure. */
import type { Counts, Point } from "./bim-model-from-scratch-plan.ts";

/** 🏡️ A house of 8 by 6 m with one partition, drawn on the ground floor from (0, 0) at its lower left corner. */
export const SMALL = {
  width: 8, depth: 6, partition: 5,
  /** ✍️ The outline as an author draws it: where the pointer points, and the length typed. */
  outline: [{ towards: [1, 0], length: 8 }, { towards: [0, 1], length: 6 }, { towards: [-1, 0], length: 8 }, { towards: [0, -1], length: 6 }] as readonly { readonly towards: Point; readonly length: number }[],
  doors: [[2, 0], [5, 4]] as readonly Point[],
  windows: [[6.5, 0], [8, 3], [2.5, 6], [0, 3]] as readonly Point[],
  rooms: [[2.5, 2], [6.5, 2]] as readonly Point[],
  stair: [[0.8, 1.2], [4.2, 1.2]] as readonly Point[],
} as const;

const WALLS = SMALL.outline.length + 1;
/** ➕️ What each step adds, by the kinds of the Properties summary. Kinds a step may bring besides are listed nowhere and only told. */
export const SMALL_ADDS: Readonly<Record<string, Counts>> = {
  outline: { building: 1, storey: 1, wall: SMALL.outline.length, "wall-type": 1 },
  partition: { wall: 1 },
  doors: { opening: SMALL.doors.length },
  windows: { opening: SMALL.windows.length },
  slab: { slab: 1 },
  rooms: { space: SMALL.rooms.length },
  stair: { stair: 1 },
  "upper-storey": { storey: 1, wall: WALLS },
  roof: { roof: 1 },
  dimension: { dimension: 1 },
  section: { view: 1 },
  sheet: { sheet: 1, viewport: 1 },
  schedule: { schedule: 1 },
};
/** 🔁️ The kinds an IFC file carries there and back; views, sheets, schedules and dimensions stay behind. */
export const ROUND_TRIP = ["storey", "wall", "opening", "slab", "space", "stair", "roof"] as const;

/** 🔬️ What the exported file must hold: the classes with their number, the lengths of the walls of one storey and the clear area of the outline. */
export function smallHouseIfc(model: Counts): { classes: Counts; wallLengths: readonly number[]; storeys: number; footprint: number } {
  return {
    classes: { IfcBuilding: 1, IfcBuildingStorey: model.storey ?? 0, IfcWall: model.wall ?? 0, IfcDoor: SMALL.doors.length, IfcWindow: SMALL.windows.length, IfcSpace: model.space ?? 0, IfcStair: model.stair ?? 0, IfcRoof: model.roof ?? 0 },
    wallLengths: [...SMALL.outline.map((side) => side.length), SMALL.depth].sort((left, right) => left - right),
    storeys: model.storey ?? 0,
    footprint: SMALL.width * SMALL.depth,
  };
}
