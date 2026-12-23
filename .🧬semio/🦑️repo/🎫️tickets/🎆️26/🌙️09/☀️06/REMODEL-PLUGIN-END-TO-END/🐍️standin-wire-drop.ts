/** 🪢️ Stands in for the node graph's wire drop while its module has not arrived: the feature is off, so a wire dropped on empty canvas opens nothing. Remodel has no node graph. */
export interface WireDrop {
  readonly nodeId: string;
}

/** 📥️ Reads no drop. */
export function parseWireDrop(_json: string): WireDrop | null {
  return null;
}

/** 🗂️ Leaves the catalogue as it is. */
export function wireDropSections<Sections>(sections: Sections, _operators: unknown, _wire: unknown): Sections {
  return sections;
}

/** ➕️ Adds no wired node. */
export function wireDropRow(_wire: unknown, _operators: unknown, _kind: string, _spot: Readonly<{ x: number; y: number }>): null {
  return null;
}
