/** 🚪️ Registered Program conversion edges using the shared wire contract. */
import { parseDialectCoordinate, type IoEntryDescriptor } from "@semio-tech/framework/io/schema";
/** 🚪️ Program's declared JSON boundary owns numeric transport conversion. */
export { deserializeProgramJson } from "./📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🟦️.ts";
export { serializeProgramJson } from "./📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🟦️.ts";

const PROGRAM = parseDialectCoordinate("s.architect.program@1/*");
const TABLE = parseDialectCoordinate("s.stdio.semio@v1/table");
const DOCUMENT = parseDialectCoordinate("s.stdio.semio@v1/document");
const GRAPH = parseDialectCoordinate("s.stdio.semio@v1/graph");
const MODEL = parseDialectCoordinate("s.stdio.semio@v1/model");
const JSON_DIALECT = parseDialectCoordinate("s.stdio.json@rfc8259/*");
const TXT = parseDialectCoordinate("s.stdio.txt@utf-8/*");
const CSV = parseDialectCoordinate("s.stdio.csv@rfc4180/*");
const TSV = parseDialectCoordinate("s.stdio.tsv@iana/*");
const ZIP = parseDialectCoordinate("s.stdio.zip@2.0/*");
const XLSX = parseDialectCoordinate("s.stdio.xlsx@ecma-376/*");

/** 🧾️ The edges in the order the artifact registers them. */
export const ioEntries: IoEntryDescriptor[] = [
  { from: PROGRAM, into: TABLE, fidelity: "Lossy", sniffs: false },
  { from: TABLE, into: PROGRAM, fidelity: "Lossy", sniffs: true },
  { from: PROGRAM, into: DOCUMENT, fidelity: "Lossy", sniffs: false },
  { from: PROGRAM, into: GRAPH, fidelity: "Lossy", sniffs: false },
  { from: GRAPH, into: PROGRAM, fidelity: "Lossy", sniffs: true },
  { from: PROGRAM, into: MODEL, fidelity: "Lossy", sniffs: false },
  { from: MODEL, into: PROGRAM, fidelity: "Lossy", sniffs: true },
  { from: PROGRAM, into: JSON_DIALECT, fidelity: "Exact", sniffs: false },
  { from: JSON_DIALECT, into: PROGRAM, fidelity: "Exact", sniffs: true },
  { from: PROGRAM, into: TXT, fidelity: "Exact", sniffs: false },
  { from: TXT, into: PROGRAM, fidelity: "Exact", sniffs: true },
  { from: PROGRAM, into: CSV, fidelity: "Lossy", sniffs: false },
  { from: CSV, into: PROGRAM, fidelity: "Lossy", sniffs: true },
  { from: PROGRAM, into: TSV, fidelity: "Lossy", sniffs: false },
  { from: PROGRAM, into: ZIP, fidelity: "Semantic", sniffs: false },
  { from: PROGRAM, into: XLSX, fidelity: "Lossy", sniffs: false },
];
