// 🚪️ IoEntryDescriptor[] mirror for `s.writer.writer@1/*` (ticket
// 26/08/17/CLEAN-ARTIFACT-STANDARD-SUBSET-MECHANISM). Mirrors the real Rust `io()` entries
// (`🦀️.rs`) — one `Serializer`/`Deserializer` pair per foreign stdio dialect this subset
// bridges to (json is Exact via full serde round trip; txt/md/pdf/docx/html are Lossy — the readable
// document through the exchange mapping, no `schema`/`id`/`uri`). Shaped inline (no generated
// `IoEntryDescriptor` type checked in anywhere yet in this repo) so this file has no fragile
// forward reference; swap for a real import once owned schema generation lands.
export interface IoEntryDescriptorMirror {
  from: string;
  into: string;
  fidelity: "Exact" | "Canonical" | "Semantic" | "Lossy";
  sniffs: boolean;
}

const WRITER = "s.writer.writer@1/*";
const TXT = "framework.io.text@utf-8/*";
const JSON_DIALECT = "s.stdio.json@rfc8259/*";
const MD = "s.stdio.md@commonmark/*";
const PDF = "s.stdio.pdf@1.7/base";
const DOCX = "s.stdio.docx@ecma-376/*";
const HTML = "s.stdio.html@5/*";

export const ioEntries: IoEntryDescriptorMirror[] = [
  { from: TXT, into: WRITER, fidelity: "Lossy", sniffs: false },
  { from: WRITER, into: TXT, fidelity: "Lossy", sniffs: false },
  { from: JSON_DIALECT, into: WRITER, fidelity: "Exact", sniffs: false },
  { from: WRITER, into: JSON_DIALECT, fidelity: "Exact", sniffs: false },
  { from: MD, into: WRITER, fidelity: "Lossy", sniffs: false },
  { from: WRITER, into: MD, fidelity: "Lossy", sniffs: false },
  { from: PDF, into: WRITER, fidelity: "Lossy", sniffs: false },
  { from: WRITER, into: PDF, fidelity: "Lossy", sniffs: false },
  { from: DOCX, into: WRITER, fidelity: "Lossy", sniffs: false },
  { from: WRITER, into: DOCX, fidelity: "Lossy", sniffs: false },
  { from: HTML, into: WRITER, fidelity: "Lossy", sniffs: false },
  { from: WRITER, into: HTML, fidelity: "Lossy", sniffs: false },
];
