import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const supplied = process.argv[2];
if (!supplied || !process.env.SEMIO_MACHINE_STATE_DIRECTORY) {
  console.log("The launcher did not supply the machine-state override.");
} else {
  const source = resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts");
  const { machinePathV1, machineStateDirectoryV1 } = await import(pathToFileURL(source).href);
  const owner = resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🧰️toolchains/🟦️.ts");
  const { toolchainRootsV1 } = await import(pathToFileURL(owner).href);
  const root = resolve(".");
  const retained = resolve(process.env.SEMIO_MACHINE_STATE_DIRECTORY) === resolve(supplied);
  console.log(JSON.stringify({ retained, selected: machineStateDirectoryV1(), ledger: machinePathV1(root, ".cache/b/l"), toolchain: toolchainRootsV1(root), units: supplied.length }));
}
