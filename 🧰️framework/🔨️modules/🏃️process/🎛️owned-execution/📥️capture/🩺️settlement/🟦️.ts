import type {OwnedChildSettlementV1} from "../../🏁️settlement/🟦️.ts";

/** 🧾️ Refuses a forced stream close without exposing captured output. */
export function ownedCaptureIncompleteV1(settlement:OwnedChildSettlementV1,program:string):Error|undefined{
 if(settlement.kind!=="force")return undefined;
 const cause=Object.freeze({version:1,kind:"output-incomplete",program:program.length>256?program.slice(-256):program,programTruncated:program.length>256,status:settlement.code,signal:settlement.signal});
 return Error("Owned child output incomplete",{cause});
}
