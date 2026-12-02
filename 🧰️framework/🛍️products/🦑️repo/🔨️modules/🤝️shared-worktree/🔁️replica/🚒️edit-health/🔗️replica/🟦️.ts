import type {ReplicaV1} from"../../🟦️.ts";
import{createEditHealthRuntimeV1,type EditHealthOptionsV1,type EditHealthRuntimeV1}from"../🟦️.ts";

export type{EditHealthOptionsV1};

const runtimes=new WeakMap<ReplicaV1,EditHealthRuntimeV1>();

/** 🔗️ Gives a replica its edit health runtime when the options ask for one (`true`: the real compiler adapters, an object: the ports of a test); a replica without it never checks anything.
 * @see ../🟦️.ts */
export function attachEditHealthV1(replica:ReplicaV1,options:EditHealthOptionsV1|undefined):void{
 if(options===undefined||options===false)return;
 runtimes.set(replica,createEditHealthRuntimeV1({worktree:replica.settings.worktree,storeRoot:replica.settings.storeRoot,originId:replica.settings.originId,options,say:event=>{replica.say(event);}}));
}

/** 🩸 Hands the paths this machine just published to the checker of the replica, which checks them after a coalescing window, off the publication path and under the capacity grant of the host; it never waits, throws or holds an edit back.
 * @see ../🟦️.ts */
export function noteEditHealthV1(replica:ReplicaV1,paths:readonly string[]):void{
 if(paths.length===0)return;
 try{runtimes.get(replica)?.note(paths);}catch{}
}

/** 🧴 Stops the checker of a replica and cancels the check in flight. */
export async function detachEditHealthV1(replica:ReplicaV1):Promise<void>{
 await runtimes.get(replica)?.close();
}
