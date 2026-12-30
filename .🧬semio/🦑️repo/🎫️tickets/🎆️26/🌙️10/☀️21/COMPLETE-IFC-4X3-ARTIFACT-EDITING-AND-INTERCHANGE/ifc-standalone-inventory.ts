/** 📦 Captures the exact standalone Pages asset roster. */
import assert from "node:assert/strict";
import {inspectStandaloneIfcPages} from "./ifc-standalone-split-inventory.ts";
export {inspectStandaloneIfcPages};

if(import.meta.main){
  assert.ok(process.argv[2],"Provide an emitted standalone IFC directory");
  const asset=await inspectStandaloneIfcPages(process.argv[2]);
  console.log(JSON.stringify({sha256:asset.sha256,files:asset.files.length,bytes:asset.bytes}));
}
