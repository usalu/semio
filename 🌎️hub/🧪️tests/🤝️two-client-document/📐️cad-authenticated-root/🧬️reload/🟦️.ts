import {isDeepStrictEqual} from "node:util";

/** 🔄️ A fresh client for the same author must still open the same checkpoint and remain distinct from the other author. */
export function cadReloadMatchesV1(input:Readonly<{firstClientId:string;reloadClientId:string;firstToken:string;reloadToken:string;otherToken:string;firstActor:string;reloadActor:string;otherActor:string;firstCheckpoint:unknown;reloadCheckpoint:unknown}>):boolean{
 return input.firstClientId!==input.reloadClientId&&input.firstToken===input.reloadToken&&input.firstToken!==input.otherToken&&input.firstActor!==input.otherActor&&input.reloadActor!==input.otherActor&&isDeepStrictEqual(input.firstCheckpoint,input.reloadCheckpoint);
}
