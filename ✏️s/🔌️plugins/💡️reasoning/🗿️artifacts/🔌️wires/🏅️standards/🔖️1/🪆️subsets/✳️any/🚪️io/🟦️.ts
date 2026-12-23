// 🚪️ IoEntryDescriptor[] mirror of the Rust `io()` entries of `s.reasoning.wires@1/*`, in the same order.
export interface IoEntryDescriptorMirror {
  from: string;
  into: string;
  fidelity: "Exact" | "Canonical" | "Semantic" | "Lossy";
  sniffs: boolean;
}

const WIRES = "s.reasoning.wires@1/*";
const JSON_DIALECT = "s.stdio.json@rfc8259/*";
const TXT = "framework.io.text@utf-8/*";
const GRAPH = "s.stdio.semio@v1/graph";

export const ioEntries: IoEntryDescriptorMirror[] = [
  { from: WIRES, into: JSON_DIALECT, fidelity: "Exact", sniffs: false },
  { from: JSON_DIALECT, into: WIRES, fidelity: "Exact", sniffs: true },
  { from: WIRES, into: TXT, fidelity: "Exact", sniffs: false },
  { from: TXT, into: WIRES, fidelity: "Exact", sniffs: true },
  { from: GRAPH, into: WIRES, fidelity: "Exact", sniffs: true },
];
