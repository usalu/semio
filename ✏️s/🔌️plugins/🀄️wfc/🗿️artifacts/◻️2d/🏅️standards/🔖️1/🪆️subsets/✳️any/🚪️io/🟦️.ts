// 🚪️ IO mirror for `s.wfc.wfc2d@1/*`: the text carrier and the drawing hub rows of the Rust `io()`, in the same order,
// plus the five native languages, which is what a TS caller needs to name a channel.

export interface IoEntryDescriptorMirror {
  from: string;
  into: string;
  fidelity: "Exact" | "Canonical" | "Semantic" | "Lossy";
  sniffs: boolean;
}

export const WFC_2D_DIALECT = "s.wfc.wfc2d@1/*";

/** 🗣️ The five native languages, by `dsl::LanguageRole`. */
export const WFC_2D_NATIVE_LANGUAGES = {
  document: "wfc.wfc2d",
  ops: "wfc.wfc2d.op",
  diff: "wfc.wfc2d.diff",
  pack: "wfc.wfc2d.pack",
  spr: "wfc.wfc2d.spr",
} as const;

/** 🚪️ The registered rows. */
export const WFC_2D_IO_ENTRIES: readonly IoEntryDescriptorMirror[] = [
  { from: WFC_2D_DIALECT, into: "framework.io.text", fidelity: "Exact", sniffs: false },
  { from: "framework.io.text", into: WFC_2D_DIALECT, fidelity: "Exact", sniffs: true },
  { from: WFC_2D_DIALECT, into: "s.stdio.semio@v1/drawing", fidelity: "Lossy", sniffs: false },
  { from: "s.stdio.semio@v1/drawing", into: WFC_2D_DIALECT, fidelity: "Lossy", sniffs: true },
];
