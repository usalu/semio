import assert from "node:assert/strict";
import {readJackPublicationTransitionV1} from "./o2-final-proof";
import {verifyO12StageV1} from "./prepare-o12-stage";
/** 🪪 Verifies the independently derived exact o12 transition and its retained native stage. */
export async function verifyCore2PriorEntriesV1(generated:string){
 const [expected,stage]=await Promise.all([readJackPublicationTransitionV1(generated),verifyO12StageV1(generated)]);
 assert.equal(stage.manifestSha256,"ee28b0603d3f461e329c985b3d8d61626f9d0911f61ffb57421c5f7885b85987");
 assert.deepEqual(stage.entries,expected);return expected;
}
