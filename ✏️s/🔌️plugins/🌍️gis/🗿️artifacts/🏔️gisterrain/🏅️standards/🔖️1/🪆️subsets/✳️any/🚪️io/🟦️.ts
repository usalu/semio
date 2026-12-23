/** 🚪️ Registered gisterrain hub edges using the shared wire contract. */
import { parseDialectCoordinate, type IoEntryDescriptor } from "@semio-tech/framework/io/schema";

const NATIVE = parseDialectCoordinate("s.gis.gisterrain@1/*");
const IMAGE = parseDialectCoordinate("s.stdio.semio@v1/image");
const MESH = parseDialectCoordinate("s.stdio.semio@v1/mesh");

export const ioEntries: IoEntryDescriptor[] = [
  { from: IMAGE, into: NATIVE, fidelity: "Lossy", sniffs: true },
  { from: MESH, into: NATIVE, fidelity: "Lossy", sniffs: true },
  { from: NATIVE, into: IMAGE, fidelity: "Lossy", sniffs: false },
  { from: NATIVE, into: MESH, fidelity: "Lossy", sniffs: false },
];
