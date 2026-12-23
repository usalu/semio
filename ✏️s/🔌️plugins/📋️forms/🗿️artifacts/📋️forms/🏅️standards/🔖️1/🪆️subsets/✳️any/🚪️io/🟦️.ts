// 🚪️ IoEntryDescriptor[] mirror for `s.forms.forms@1/*`: one entry per `Serializer`/`Deserializer` leaf `🦀️.rs` registers. json and
// zip carry the whole document; csv, tsv and xlsx carry the definition and responses tables and are lossy.
export interface IoEntryDescriptorMirror {
  from: string;
  into: string;
  fidelity: "Exact" | "Canonical" | "Semantic" | "Lossy";
  sniffs: boolean;
}

const FORMS = "s.forms.forms@1/*";
const JSON_DIALECT = "s.stdio.json@rfc8259/*";
const CSV = "s.stdio.csv@rfc4180/*";
const TSV = "s.stdio.tsv@iana/*";
const XLSX = "s.stdio.xlsx@ecma-376/*";
const ZIP = "s.stdio.zip@2.0/*";

export const ioEntries: IoEntryDescriptorMirror[] = [
  { from: FORMS, into: JSON_DIALECT, fidelity: "Exact", sniffs: false },
  { from: JSON_DIALECT, into: FORMS, fidelity: "Exact", sniffs: false },
  { from: FORMS, into: CSV, fidelity: "Lossy", sniffs: false },
  { from: CSV, into: FORMS, fidelity: "Lossy", sniffs: false },
  { from: FORMS, into: TSV, fidelity: "Lossy", sniffs: false },
  { from: TSV, into: FORMS, fidelity: "Lossy", sniffs: false },
  { from: FORMS, into: XLSX, fidelity: "Lossy", sniffs: false },
  { from: XLSX, into: FORMS, fidelity: "Lossy", sniffs: false },
  { from: FORMS, into: ZIP, fidelity: "Lossy", sniffs: false },
  { from: ZIP, into: FORMS, fidelity: "Lossy", sniffs: false },
];
