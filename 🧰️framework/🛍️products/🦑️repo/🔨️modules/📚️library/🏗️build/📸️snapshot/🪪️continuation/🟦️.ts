import {pinScopeV1} from "../../🏛️sealed/🪪️pin-scope/🟦️.ts";
import {holdInheritedPartitionPinV1,pinnedCommandEnvironmentV1} from "../../🏛️sealed/📍️establish/🟦️.ts";
import {partitionGroupDigestV1,readPartitionPinV1,releasePartitionPinV1} from "../../🏛️sealed/🔀️partition/📌️retention/🟦️.ts";

/** 🪪️ Holds the exact inherited group for a same-command snapshot continuation. */
export function snapshotContinuationPinV1(environment:NodeJS.ProcessEnv,child:NodeJS.ProcessEnv):Readonly<{environment:NodeJS.ProcessEnv;release:()=>void}>{
 if(pinScopeV1(environment)!=="inherit")return {environment:child,release:()=>{}};
 const token=environment.SEMIO_SEALED_PARTITION_PIN,root=environment.SEMIO_SEALED_PARTITION_ROOT,digest=environment.SEMIO_SEALED_PARTITION_DIGEST,door=environment.SEMIO_SEALED_DOOR_DIGEST;
 const group=token&&root?readPartitionPinV1(root,token):undefined;
 if(!root||!group||partitionGroupDigestV1(group)!==digest||group.door.digest!==door)throw Error("Authenticated snapshot continuation partition required");
 const held=holdInheritedPartitionPinV1(root,environment,{route:"inherited",group});
 if("refusal" in held||!held.lease)throw Error("Held snapshot continuation partition required");
 const pinned=pinnedCommandEnvironmentV1(environment,held,root),names=["SEMIO_SEALED_PARTITION_PIN","SEMIO_SEALED_PARTITION_ROOT","SEMIO_SEALED_PARTITION_DIGEST","SEMIO_SEALED_DOOR_DIGEST","SEMIO_SEALED_PARTITION_OWNER"] as const;
 return {environment:{...child,...Object.fromEntries(names.map(name=>[name,pinned[name]]))},release:()=>releasePartitionPinV1(root,held.lease!)};
}
