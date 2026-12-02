import {snapshotDueV1,snapshotRunV1} from "../🟦️.ts";
import {snapshotArgumentPathsV1,snapshotCargoArgumentDirectoryV1} from "../⏩️advance/🟦️.ts";

/** 🧾️ The request the front door hands to `snapshotRunV1`: the command line goes to the child exactly as typed, the leading `repo` of the launcher included, because the child enters the same door and the router behind it dispatches on that first word (`repo`, `build`, `test`); dropping it made the child read `cargo` or `run` as a router command. */
export function snapshotDoorRequestV1(root:string,typed:readonly string[],operation:readonly string[],environment:NodeJS.ProcessEnv,mode:NonNullable<ReturnType<typeof snapshotDueV1>>,entry:string,cwd:string):Parameters<typeof snapshotRunV1>[0]{
 const extraDirectory=operation[0]==="cargo"?snapshotCargoArgumentDirectoryV1(root,cwd,typed):undefined;
 return {root,cwd,operation,mode,entry,arguments:typed,environment,extraPaths:snapshotArgumentPathsV1(root,cwd,typed),...(extraDirectory===undefined?{}:{extraDirectory})};
}

/** 🚪️ The hook of the front door: a command of the snapshot policy runs on a consistent source snapshot of the checkout (see `snapshotRunV1`); the exit code of the command, or nothing when it runs on in this process (a command outside the policy, a capture that failed, `digest` mode). */
export async function snapshotDoorV1(root:string,typed:readonly string[],operation:readonly string[],environment:NodeJS.ProcessEnv):Promise<number|undefined>{
 const mode=snapshotDueV1(operation,environment);
 if(mode===undefined)return undefined;
 const outcome=await snapshotRunV1(snapshotDoorRequestV1(root,typed,operation,environment,mode,process.argv[1]??"",process.cwd()));
 return outcome.kind==="spawned"?outcome.code:undefined;
}
