import {createHash} from "node:crypto";
import {createReadStream} from "node:fs";
import {resolve} from "node:path";
import {withAcceptanceSourceCutV1} from "./bim-acceptance-runner.mjs";
import {checkOrdinaryStageSourceOnlyV1,validateOrdinaryInventoryV1} from "./bim-stage-binding.mjs";
import {proveBimCompilerInputsV1} from "./bim-host-extern-graph.mjs";

export function verifyOrdinaryBimCompilerProofV1(stage, contract, source, receipt, sourceRoot, componentSha) {
  checkOrdinaryStageSourceOnlyV1(stage, contract, source);
  const host = new Map(), wasm = new Map();
  for (const {path, post} of stage.files) {
    const kind = contract.classes[path];
    if (kind === "host") host.set(path, post);
    else if (kind === "runtime") wasm.set(path, post);
  }
  return proveBimCompilerInputsV1(receipt, sourceRoot, componentSha, host, wasm);
}

export async function verifyOrdinaryBimCompilerCutV1({inventory, contract, workspace, sourceRoot, cut, receipt, componentSha, signal, hold}) {
  const stage = validateOrdinaryInventoryV1(inventory, contract);
  return withAcceptanceSourceCutV1(workspace, sourceRoot, cut, signal, hold, async () => {
    const source = new Map();
    for (const {path} of stage.files) {
      signal.throwIfAborted();
      const hash = createHash("sha256");
      for await (const chunk of createReadStream(resolve(sourceRoot, path), {signal})) hash.update(chunk);
      source.set(path, hash.digest("hex"));
    }
    signal.throwIfAborted();
    return verifyOrdinaryBimCompilerProofV1(stage, contract, source, receipt, sourceRoot, componentSha);
  });
}
