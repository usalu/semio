/** 🧭️ Energy-model mutation payloads of the `selection` group: the TypeScript twin of the Rust leaf `↔️move`. */
/** ↔️ `move-selection` payload. */
export interface MoveSelection {
  readonly mutation: "moveSelection";
  readonly ids: readonly number[];
  readonly offsetM: readonly [number, number, number];
}
