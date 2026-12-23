/** 🚪️ Registered gismap hub edges using the shared wire contract. */
import { parseDialectCoordinate, type IoEntryDescriptor } from "@semio-tech/framework/io/schema";

const NATIVE = parseDialectCoordinate("s.gis.gismap@1/*");
const DRAWING = parseDialectCoordinate("s.stdio.semio@v1/drawing");
const TABLE = parseDialectCoordinate("s.stdio.semio@v1/table");

export const ioEntries: IoEntryDescriptor[] = [
  { from: DRAWING, into: NATIVE, fidelity: "Lossy", sniffs: true },
  { from: TABLE, into: NATIVE, fidelity: "Semantic", sniffs: true },
  { from: NATIVE, into: DRAWING, fidelity: "Lossy", sniffs: false },
  { from: NATIVE, into: TABLE, fidelity: "Lossy", sniffs: false },
];
