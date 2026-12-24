/** 🚪️ The TypeScript mirror of the IDF conversion-graph edges, in the order of the Rust registration. */
export const ioEntries = [
  { from: { artifactKind: "framework.io.text", standard: "utf-8", subset: "*" }, into: { artifactKind: "s.stdio.idf", standard: "25.2", subset: "*" }, fidelity: "canonical", sniffs: true },
  { from: { artifactKind: "s.stdio.idf", standard: "25.2", subset: "*" }, into: { artifactKind: "framework.io.text", standard: "utf-8", subset: "*" }, fidelity: "exact", sniffs: false },
] as const;
