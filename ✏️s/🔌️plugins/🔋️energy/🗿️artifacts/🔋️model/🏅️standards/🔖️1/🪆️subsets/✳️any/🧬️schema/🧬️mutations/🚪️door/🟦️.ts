/** 🧾️ Energy-model mutation payloads of the `door` group: the TypeScript twin of the Rust leaves below `./`, one interface per leaf, wire-tagged by the camelCase variant name. */
/** 🛎️ `create-door` payload. */
export interface CreateDoor {
  readonly mutation: "createDoor";
  readonly id: number;
  readonly name: string;
  readonly surfaceId: number;
  readonly constructionId: number;
  readonly areaM2: number;
  readonly heightM: number;
  readonly sillHeightM: number;
  readonly verticesM: readonly (readonly [number, number, number])[];
  readonly index: number | null;
}

/** 🗝️ `delete-door` payload. */
export interface DeleteDoor {
  readonly mutation: "deleteDoor";
  readonly id: number;
}

/** 🔐️ `rename-door` payload. */
export interface RenameDoor {
  readonly mutation: "renameDoor";
  readonly id: number;
  readonly newName: string;
}

/** 🛗️ `change-door-surface` payload. */
export interface ChangeDoorSurface {
  readonly mutation: "changeDoorSurface";
  readonly id: number;
  readonly newSurfaceId: number;
}

/** 🪜️ `change-door-construction` payload. */
export interface ChangeDoorConstruction {
  readonly mutation: "changeDoorConstruction";
  readonly id: number;
  readonly newConstructionId: number;
}

/** 🚏️ `change-door-area` payload. */
export interface ChangeDoorArea {
  readonly mutation: "changeDoorArea";
  readonly id: number;
  readonly newAreaM2: number;
}

/** ⛩️ `change-door-height` payload. */
export interface ChangeDoorHeight {
  readonly mutation: "changeDoorHeight";
  readonly id: number;
  readonly newHeightM: number;
}

/** 🕌️ `change-door-sill-height` payload. */
export interface ChangeDoorSillHeight {
  readonly mutation: "changeDoorSillHeight";
  readonly id: number;
  readonly newSillHeightM: number;
}

/** 🧵️ `replace-door-vertices` payload. */
export interface ReplaceDoorVertices {
  readonly mutation: "replaceDoorVertices";
  readonly id: number;
  readonly newVerticesM: readonly (readonly [number, number, number])[];
}
