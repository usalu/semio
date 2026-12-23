/** 🚪️ Registered Layout IO metadata using the shared wire contract. */
import { parseDialectCoordinate, type IoEntryDescriptor } from "@semio-tech/framework/io/schema";

const LAYOUT = parseDialectCoordinate("s.layout.layout@1/*");
const DRAWING = parseDialectCoordinate("s.stdio.semio@v1/drawing");
const DOCUMENT = parseDialectCoordinate("s.stdio.semio@v1/document");
const IMAGE = parseDialectCoordinate("s.stdio.semio@v1/image");
const PRESENTATION = parseDialectCoordinate("s.stdio.semio@v1/presentation");
const JSON_DIALECT = parseDialectCoordinate("s.stdio.json@rfc8259/*");
const PDF = parseDialectCoordinate("s.stdio.pdf@1.7/*");
const STEP = parseDialectCoordinate("s.stdio.step@ap214/*");
const IDML = parseDialectCoordinate("s.stdio.idml@8.0/*");
const ZIP = parseDialectCoordinate("s.stdio.zip@2.0/*");

export const ioEntries: IoEntryDescriptor[] = [
  { from: LAYOUT, into: DRAWING, fidelity: "Lossy", sniffs: false },
  { from: DRAWING, into: LAYOUT, fidelity: "Lossy", sniffs: true },
  { from: LAYOUT, into: DOCUMENT, fidelity: "Lossy", sniffs: false },
  { from: DOCUMENT, into: LAYOUT, fidelity: "Lossy", sniffs: true },
  { from: IMAGE, into: LAYOUT, fidelity: "Lossy", sniffs: true },
  { from: LAYOUT, into: PRESENTATION, fidelity: "Lossy", sniffs: false },
  { from: LAYOUT, into: JSON_DIALECT, fidelity: "Exact", sniffs: false },
  { from: JSON_DIALECT, into: LAYOUT, fidelity: "Exact", sniffs: true },
  { from: LAYOUT, into: PDF, fidelity: "Lossy", sniffs: false },
  { from: PDF, into: LAYOUT, fidelity: "Lossy", sniffs: true },
  { from: LAYOUT, into: STEP, fidelity: "Lossy", sniffs: false },
  { from: STEP, into: LAYOUT, fidelity: "Lossy", sniffs: true },
  { from: LAYOUT, into: IDML, fidelity: "Lossy", sniffs: false },
  { from: IDML, into: LAYOUT, fidelity: "Lossy", sniffs: true },
  { from: ZIP, into: LAYOUT, fidelity: "Semantic", sniffs: true },
];
