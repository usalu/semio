import {capturedCommandLineFitsV1,capturedLoaderArgumentsV1} from "../../🍞️bun/🚚️launch/🟨️.mjs";
import {resolve} from "node:path";
import {sourceSnapshotFileVariableV1} from "../🟦️.ts";

/** 🧪 Selects streamed input for command tests that exercise the caller-owned snapshot. */
export const streamSnapshotPortsV1 = {
  resolve, sourceSnapshotFileVariableV1, capturedCommandLineFitsV1, capturedLoaderArgumentsV1,
  nativeSourceMaterializerV1: () => undefined,
  captureCompilerBuildSourceInventoryV1: () => { throw Error("Unexpected native inventory"); },
  withNativeSourceSnapshotV1: () => { throw Error("Unexpected native snapshot"); },
};
