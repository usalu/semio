/** 🧺️ Energy-model mutation payloads of the `bulk` group: the TypeScript twin of the Rust leaf `🧾️apply-batch` and the schema of `🗺️apply-arrangement`. */

/** 🧱️ `count` mutations of one kind: shared inputs and one array of `count` values per differing input. */
export interface BatchGroup {
  readonly mutation: string;
  readonly count: number;
  readonly shared: Readonly<Record<string, unknown>>;
  readonly columns: Readonly<Record<string, readonly unknown[]>>;
}

/** 🧾️ `apply-batch` payload. */
export interface ApplyBatch {
  readonly mutation: "applyBatch";
  readonly groups: readonly BatchGroup[];
}

/** 🗺️ One arrangement of zones; angles are degrees counter-clockwise seen from above, lengths metres. */
export type Arrangement =
  | { readonly kind: "copy"; readonly offsetM: readonly [number, number, number] }
  | { readonly kind: "array"; readonly count: number; readonly offsetM: readonly [number, number, number] }
  | { readonly kind: "mirror"; readonly fromM: readonly [number, number]; readonly toM: readonly [number, number]; readonly inPlace: boolean }
  | { readonly kind: "rotate"; readonly degrees: number; readonly pivotM: readonly [number, number] | null; readonly inPlace: boolean }
  | { readonly kind: "storeys"; readonly count: number; readonly heightM: number };

/** 🗺️ `apply-arrangement` payload. */
export interface ApplyArrangement {
  readonly mutation: "applyArrangement";
  readonly ids: readonly number[];
  readonly arrangement: Arrangement;
}
