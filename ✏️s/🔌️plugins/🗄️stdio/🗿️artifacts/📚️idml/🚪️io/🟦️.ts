/** 🚪️ The TypeScript mirror of the IDML conversion-graph edges, in the order of the Rust registration. */
export const ioEntries = [
  { from: { artifactKind: "framework.io.binary", standard: "raw", subset: "*" }, into: { artifactKind: "s.stdio.idml", standard: "8.0", subset: "*" }, fidelity: "canonical", sniffs: true },
  { from: { artifactKind: "s.stdio.idml", standard: "8.0", subset: "*" }, into: { artifactKind: "framework.io.binary", standard: "raw", subset: "*" }, fidelity: "exact", sniffs: false },
] as const;
