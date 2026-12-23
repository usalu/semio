/** 🧬️ Lowpoly snapshot schema — artifact-lane fields only. */
import type { LowpolyGroup, LowpolyObject } from "../🟦️.ts";
import {parseLowpolyArtifact}from"../🟦️.ts";

export interface LowpolySnapshot {
  /** 📐️ @state artifact */
  schema: string;
  /** 📦️ @state artifact */
  objects: LowpolyObject[];
  /** 🗂️ @state artifact */
  groups?: LowpolyGroup[];
}
/** 🛂️ Validate precisely the persisted Lowpoly schema and ordered objects. */
export function parseLowpolySnapshot(value:unknown):LowpolySnapshot{return parseLowpolyArtifact(value);}
