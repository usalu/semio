import {takeResolutionsV1} from "../🟦️.ts";
import {resolveConflictV1} from "../../../🛬️materialise/🟦️.ts";
import type {ReplicaV1} from "../../../🟦️.ts";

/** 🛠️ Takes the queued resolution commands (`repo replica conflicts --resolve <path> --keep-local|--take-theirs|--merge`) and resolves each conflict; a command that cannot close its conflict (a merge that clashes) is dropped and the conflict stays open. */
export async function tendResolutionsV1(replica:ReplicaV1):Promise<number>{
 let closed=0;
 for(const {path,choice} of takeResolutionsV1(replica.settings.worktree))if(await resolveConflictV1(replica,path,choice))closed++;
 return closed;
}
