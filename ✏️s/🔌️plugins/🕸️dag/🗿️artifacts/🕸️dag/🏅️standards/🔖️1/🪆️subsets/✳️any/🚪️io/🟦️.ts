// 🚪️ IoEntryDescriptor[] mirror of the Rust `io()` entries of `s.dag.dag@1/*`, in the same order.
export interface IoEntryDescriptorMirror {
  from: string;
  into: string;
  fidelity: "Exact" | "Canonical" | "Semantic" | "Lossy";
  sniffs: boolean;
}

const DAG = "s.dag.dag@1/*";
const JSON_DIALECT = "s.stdio.json@rfc8259/*";
const TXT = "framework.io.text@utf-8/*";
const GRAPH = "s.stdio.semio@v1/graph";

export const ioEntries: IoEntryDescriptorMirror[] = [
  { from: DAG, into: JSON_DIALECT, fidelity: "Exact", sniffs: false },
  { from: JSON_DIALECT, into: DAG, fidelity: "Exact", sniffs: true },
  { from: DAG, into: TXT, fidelity: "Exact", sniffs: false },
  { from: TXT, into: DAG, fidelity: "Exact", sniffs: true },
  { from: DAG, into: GRAPH, fidelity: "Exact", sniffs: false },
  { from: GRAPH, into: DAG, fidelity: "Exact", sniffs: true },
];
