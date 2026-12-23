/** 🚪️ The typed hub edges of `s.process.process3d@1/*`, in the order of the Rust `hubs::entries()`. */
import { parseDialectCoordinate, type IoEntryDescriptor } from "@semio-tech/framework/io/schema";

const PROCESS3D = parseDialectCoordinate("s.process.process3d@1/*");
const BREP = parseDialectCoordinate("s.stdio.semio@v1/brep");
const MESH = parseDialectCoordinate("s.stdio.semio@v1/mesh");
const FLOW = parseDialectCoordinate("s.stdio.semio@v1/flow");

export const ioEntries: IoEntryDescriptor[] = [
  { from: PROCESS3D, into: BREP, fidelity: "Lossy", sniffs: false },
  { from: BREP, into: PROCESS3D, fidelity: "Semantic", sniffs: true },
  { from: PROCESS3D, into: MESH, fidelity: "Lossy", sniffs: false },
  { from: MESH, into: PROCESS3D, fidelity: "Lossy", sniffs: true },
  { from: PROCESS3D, into: FLOW, fidelity: "Lossy", sniffs: false },
];
