/** 🚪️ Registered Rust IO metadata for the Sequence subset, using the shared wire contract. */
import { CARRIER_TEXT, parseDialectCoordinate, type IoEntryDescriptor } from "@semio-tech/framework/io/schema";

const SEQUENCE = parseDialectCoordinate("s.sequence.sequence@1/*");
const CSV = parseDialectCoordinate("s.stdio.csv@rfc4180/*");
const MD = parseDialectCoordinate("s.stdio.md@commonmark/*");
const JSON_DIALECT = parseDialectCoordinate("s.stdio.json@rfc8259/*");
const TSV = parseDialectCoordinate("s.stdio.tsv@iana/*");
const XLSX = parseDialectCoordinate("s.stdio.xlsx@ecma-376/*");
const SEMIO_FLOW = parseDialectCoordinate("s.stdio.semio@v1/flow");
const SEMIO_TABLE = parseDialectCoordinate("s.stdio.semio@v1/table");
const TXT = CARRIER_TEXT;

export const ioEntries: IoEntryDescriptor[] = [
  { from: SEQUENCE, into: CSV, fidelity: "Lossy", sniffs: false },
  { from: CSV, into: SEQUENCE, fidelity: "Lossy", sniffs: true },
  { from: SEQUENCE, into: MD, fidelity: "Canonical", sniffs: false },
  { from: MD, into: SEQUENCE, fidelity: "Canonical", sniffs: true },
  { from: SEQUENCE, into: JSON_DIALECT, fidelity: "Exact", sniffs: false },
  { from: JSON_DIALECT, into: SEQUENCE, fidelity: "Exact", sniffs: true },
  { from: SEQUENCE, into: TXT, fidelity: "Exact", sniffs: false },
  { from: TXT, into: SEQUENCE, fidelity: "Exact", sniffs: true },
  { from: SEQUENCE, into: TSV, fidelity: "Lossy", sniffs: false },
  { from: TSV, into: SEQUENCE, fidelity: "Lossy", sniffs: true },
  { from: SEQUENCE, into: XLSX, fidelity: "Lossy", sniffs: false },
  { from: XLSX, into: SEQUENCE, fidelity: "Lossy", sniffs: true },
  { from: SEQUENCE, into: SEMIO_FLOW, fidelity: "Exact", sniffs: false },
  { from: SEMIO_FLOW, into: SEQUENCE, fidelity: "Lossy", sniffs: true },
  { from: SEQUENCE, into: SEMIO_TABLE, fidelity: "Canonical", sniffs: false },
  { from: SEMIO_TABLE, into: SEQUENCE, fidelity: "Lossy", sniffs: true },
];
