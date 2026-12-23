// 🚪️ IoEntryDescriptor[] mirror for `s.animate.presentation@1/*`, one entry per hop of the Rust `io()`
// (`🦀️.rs`). json and txt are the native carriers (`Exact`); pptx, pdf and md go through the stdio deck
// exchange and png cuts one picture per slide, each reporting what the format cannot hold (`Lossy`).
export interface IoEntryDescriptorMirror {
  from: string;
  into: string;
  fidelity: "Exact" | "Canonical" | "Semantic" | "Lossy";
  sniffs: boolean;
}

const PRESENTATION = "s.animate.presentation@1/*";
const JSON_DIALECT = "s.stdio.json@rfc8259/*";
const MD = "s.stdio.md@commonmark/*";
const PDF = "s.stdio.pdf@1.4/*";
const PPTX = "s.stdio.pptx@ecma-376/*";
const PNG = "s.stdio.png@1.2/*";
const TXT = "framework.io.text@utf-8/*";

export const ioEntries: IoEntryDescriptorMirror[] = [
  { from: PRESENTATION, into: JSON_DIALECT, fidelity: "Exact", sniffs: false },
  { from: JSON_DIALECT, into: PRESENTATION, fidelity: "Exact", sniffs: false },
  { from: PRESENTATION, into: MD, fidelity: "Lossy", sniffs: false },
  { from: MD, into: PRESENTATION, fidelity: "Lossy", sniffs: false },
  { from: PRESENTATION, into: PDF, fidelity: "Lossy", sniffs: false },
  { from: PDF, into: PRESENTATION, fidelity: "Lossy", sniffs: false },
  { from: PRESENTATION, into: PPTX, fidelity: "Lossy", sniffs: false },
  { from: PPTX, into: PRESENTATION, fidelity: "Lossy", sniffs: false },
  { from: PRESENTATION, into: PNG, fidelity: "Lossy", sniffs: false },
  { from: PRESENTATION, into: TXT, fidelity: "Exact", sniffs: false },
  { from: TXT, into: PRESENTATION, fidelity: "Exact", sniffs: false },
];
