/** 🚪️ Registered raster conversion edges using the shared wire contract. */
import { parseDialectCoordinate, type IoEntryDescriptor } from "@semio-tech/framework/io/schema";

const RASTER = parseDialectCoordinate("s.raster.raster@1/*");
const IMAGE = parseDialectCoordinate("s.stdio.semio@v1/image");

export const ioEntries: IoEntryDescriptor[] = [
  { from: RASTER, into: IMAGE, fidelity: "Lossy", sniffs: false },
  { from: IMAGE, into: RASTER, fidelity: "Lossy", sniffs: true },
];
