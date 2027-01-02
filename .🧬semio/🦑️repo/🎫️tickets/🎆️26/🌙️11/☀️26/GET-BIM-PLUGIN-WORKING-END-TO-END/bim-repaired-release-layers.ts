import assert from "node:assert/strict";
import { join } from "node:path";
import { successorSourceLayers } from "./bim-release-successor.ts";

const original="38d87b46035973542d38d176f89002d425bda2b65c4bc69f1dbeeca60bcde91c";
const repaired="8d49f639285a13c134167636b8a4c18140d7eb930e1c34d44ad966adeb070c73";

/** 🧩 Replaces the DXF review while retaining the approved source receipts and downstream review order. */
export function repairedSuccessorSourceLayersV1(folder:string,reviewPin:string){
  const layers=successorSourceLayers(folder,reviewPin);
  const prior=layers[1];
  assert.ok(prior?.reviewPin===original && prior.output===join(folder,"🗑️generated","bim-candidate-source-1739.json"),
    "Unexpected approved DXF ancestor");
  layers[1]={...prior,review:join(folder,"🗑️generated","bim-dxf-cargo-layer-review-1739-repaired-8d49f639285a13c13416.json"),reviewPin:repaired};
  return layers;
}
