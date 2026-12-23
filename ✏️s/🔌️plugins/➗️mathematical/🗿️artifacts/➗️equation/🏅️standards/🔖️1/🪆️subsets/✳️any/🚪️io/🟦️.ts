// 🚪️ IoEntryDescriptor[] mirror for `s.mathematical.equation@1/*` (ticket
// 26/08/17/CLEAN-ARTIFACT-STANDARD-SUBSET-MECHANISM). Mirrors the real Rust `io()` entries
// (`🦀️.rs`) in order: one `Serializer`/`Deserializer` pair per foreign file dialect this subset
// bridges to (json and txt exact, md canonical, csv one row per graph node), then the semio hubs
// `text` and `value` both ways and `document` export only. Shaped inline (no generated
// `IoEntryDescriptor` type checked in anywhere yet in this repo) so this file has no fragile forward
// reference; swap for a real import once owned schema generation lands.
export interface IoEntryDescriptorMirror {
  from: string;
  into: string;
  fidelity: "Exact" | "Canonical" | "Semantic" | "Lossy";
  sniffs: boolean;
}

const EQUATION = "s.mathematical.equation@1/*";
const CSV = "s.stdio.csv@rfc4180/*";
const MD = "s.stdio.md@commonmark/*";
const JSON_DIALECT = "s.stdio.json@rfc8259/*";
const TXT = "framework.io.text@utf-8/*";
const SEMIO_TEXT = "s.stdio.semio@v1/text";
const SEMIO_VALUE = "s.stdio.semio@v1/value";
const SEMIO_DOCUMENT = "s.stdio.semio@v1/document";

export const ioEntries: IoEntryDescriptorMirror[] = [
  { from: EQUATION, into: CSV, fidelity: "Lossy", sniffs: false },
  { from: CSV, into: EQUATION, fidelity: "Lossy", sniffs: true },
  { from: EQUATION, into: MD, fidelity: "Canonical", sniffs: false },
  { from: MD, into: EQUATION, fidelity: "Canonical", sniffs: true },
  { from: EQUATION, into: JSON_DIALECT, fidelity: "Exact", sniffs: false },
  { from: JSON_DIALECT, into: EQUATION, fidelity: "Exact", sniffs: true },
  { from: EQUATION, into: TXT, fidelity: "Exact", sniffs: false },
  { from: TXT, into: EQUATION, fidelity: "Exact", sniffs: true },
  { from: EQUATION, into: SEMIO_TEXT, fidelity: "Exact", sniffs: false },
  { from: SEMIO_TEXT, into: EQUATION, fidelity: "Exact", sniffs: true },
  { from: EQUATION, into: SEMIO_VALUE, fidelity: "Exact", sniffs: false },
  { from: SEMIO_VALUE, into: EQUATION, fidelity: "Exact", sniffs: true },
  { from: EQUATION, into: SEMIO_DOCUMENT, fidelity: "Lossy", sniffs: false },
];
