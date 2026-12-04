import {isDeepStrictEqual} from "node:util";

type CreationV1=Readonly<{phase:string;requestId:string;spaceId:string;catalogGenerationId:string;ready?:unknown}>;

/** 🔁️ The creator retry retains its completed artifact while the other author cannot read the request key. */
export function cadCreationReplayMatchesV1(first:CreationV1,replay:CreationV1,peerStatus:number):boolean{
 return first.phase==="ready"&&replay.phase==="ready"&&first.ready!==undefined&&replay.ready!==undefined&&first.requestId===replay.requestId&&first.spaceId===replay.spaceId&&first.catalogGenerationId===replay.catalogGenerationId&&isDeepStrictEqual(first.ready,replay.ready)&&peerStatus===404;
}
