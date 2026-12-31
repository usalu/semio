import {createHash} from "node:crypto";
import {updates} from "./ifc-r335-overlay.ts";
const frozen=new Map([["column-depth-proof.ts",["5ec91a7fb3cf55302e8a8910e0cb3e9a230ca3770228a1051f69d95a0a9ccde2",4774]],["app.ts",["ca82cb996a36e71ad40a4c712f7e2abab8f0d951abf4924cf8c0c91bf625f952",404394]]]);
/** 🔒 Verify both guarded source preimages and frozen candidate postimages. */
export function guardedUnitDepthUpdates(){const out=updates(),expected=new Map(frozen);if(out.size!==expected.size)throw Error("ifc.r335.count");for(const [path,value] of out){const name=path.split("/").pop()!,row=expected.get(name);if(!row||createHash("sha256").update(value).digest("hex")!==row[0]||Buffer.byteLength(value)!==row[1])throw Error("ifc.r335.postimage");expected.delete(name)}if(expected.size)throw Error("ifc.r335.missing");return out}
