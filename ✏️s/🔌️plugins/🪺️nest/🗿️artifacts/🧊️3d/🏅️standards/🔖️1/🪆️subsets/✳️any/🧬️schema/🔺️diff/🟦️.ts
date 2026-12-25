/** 🔺️ The sparse delta of one `s.nest.nest3d` mutation: removed ids at their base index, inserted rows at their after index, moved ids and replaced rows. */

import type { Container3d, Part3d, Placement3d, Rules3d } from "../📸️snapshot/🟦️";

export interface Nest3dRows<Row> {
  removed: { id: string; index: number }[];
  inserted: { index: number; row: Row }[];
  moved: { id: string; from: number; to: number }[];
  modified: { id: string; patch: { row: Row | null } }[];
}

export interface Nest3dDiff {
  rules: Rules3d | null;
  parts: Nest3dRows<Part3d>;
  containers: Nest3dRows<Container3d>;
  placements: Nest3dRows<Placement3d>;
}
