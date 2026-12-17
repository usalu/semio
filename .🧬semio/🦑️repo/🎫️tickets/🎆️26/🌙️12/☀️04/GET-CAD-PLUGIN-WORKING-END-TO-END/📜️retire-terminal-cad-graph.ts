import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const live = fileURLToPath(new URL("../../../../../../../", import.meta.url)).replace(/\/$/u, "");
const root = "/Users/ueli/.lv/o/3f08/s/source-2d2e2766";
const source = "sha256:18877bd8203beac75aee6e000e314bc98ac11ecbd33d604074a009f8d6f7e4ff";
const implementation = "1a2b7e04b0207891c15d0bd894758bf0b2b9dcbfe2be459a0cb4e8fcd0658d2f";
const only = 33600;
const state = `${live}/.cache`;
const receipt = JSON.parse(readFileSync(`${root}.receipt.json`, "utf8"));
const log = readFileSync(new URL("./🗑️generated/authenticated-cad-20261216T052237.log", import.meta.url), "utf8");
if (receipt.snapshotRoot !== root || receipt.digest !== source || !log.includes(source) || !log.endsWith("EXIT=1\n")) throw Error("Original terminal CAD source receipt required");
const module = new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🛰️plan/🟨️.mjs", import.meta.url);
const { requestHostStatusV1, retireHostServiceV1 } = await import(module.href);
let verified = false;
const status = async (input: Parameters<typeof requestHostStatusV1>[0]) => {
  const found = await requestHostStatusV1(input);
  if (!verified && (!found || found.pid !== only || found.identity?.root !== root || found.identity?.state !== state || found.clients !== 1 || found.queue !== 0 || found.inFlight !== 0 || found.sliceWorkers?.length !== 0)) throw Error("Exact idle terminal CAD graph service required");
  verified = true;
  return found;
};
console.log(JSON.stringify(await retireHostServiceV1({ root, implementation, only, environment: { ...process.env, SEMIO_MACHINE_STATE_DIRECTORY: state }, status })));
