import {snapshotDueV1,snapshotRunV1} from "../🟦️.ts";
import {reserveSnapshotTerminalV1,snapshotTerminalRequestOfV1} from "../🧾️terminal/🟦️.ts";
import {snapshotArgumentPathsV1,snapshotCargoArgumentDirectoryV1} from "../⏩️advance/🟦️.ts";
import {snapshotScopeOfOperationV1} from "../🧊️frozen/📋️used/🟦️.ts";
import recoverySchema from "../../🚀️bootstrap/⌨️cli/🧬️schema/🔣️.json" with {type:"json"};

/** 🧾️ The request the front door hands to `snapshotRunV1`, with the sources the command is known to use named so the journal is never trusted for them: the command line goes to the child exactly as typed, the leading `repo` of the launcher included, because the child enters the same door and the router behind it dispatches on that first word (`repo`, `build`, `test`); dropping it made the child read `cargo` or `run` as a router command. */
export function snapshotDoorRequestV1(root:string,typed:readonly string[],operation:readonly string[],environment:NodeJS.ProcessEnv,mode:NonNullable<ReturnType<typeof snapshotDueV1>>,entry:string,cwd:string):Parameters<typeof snapshotRunV1>[0]{
 const cargo=operation[0]==="cargo"?snapshotCargoArgumentDirectoryV1(root,cwd,typed):undefined,scope=snapshotScopeOfOperationV1({root,cwd,operation,arguments:typed}),directories=[...cargo===undefined?[]:[cargo],...scope.directories];
 return {root,cwd,operation,mode,entry,arguments:typed,environment,extraPaths:[...new Set([...snapshotArgumentPathsV1(root,cwd,typed),...scope.files])],...directories.length?{extraDirectories:directories}:{}};
}

type SnapshotDoorPortsV1=Readonly<{
 capture?:typeof snapshotRunV1;
 wait?:typeof import("../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts").waitForHealthyTreeV1;
}>;

/** 🧰️ Whether the exact registered owner has no use for the generic front-door digest. */
async function ownsSourceBoundaryV1(root:string,operation:readonly string[],environment:NodeJS.ProcessEnv):Promise<boolean>{
 const policy=recoverySchema.$defs.Protocol.const,owner=policy.ownsCompilerSource;
 const [project,target]=operation[1]?.split(":")??[];
 const terminal=project===policy.terminalHooks.project&&target!==undefined&&Object.hasOwn(policy.terminalHooks.targets,target);
 if(operation[0]!=="run"||!terminal&&(project!==policy.project||target!==owner.target))return false;
 const {readNativeRepoRecoveryPlanV1}=await import("../../🚀️bootstrap/⌨️cli/🟦️.ts");
 const plan=readNativeRepoRecoveryPlanV1(root,operation),mode=environment.SEMIO_BUILD_MODE;
 return plan?.kind==="terminal-hook"||plan?.kind==="frontend"&&plan.target===owner.target&&(plan.mode??mode)===owner.mode&&(mode===undefined||mode===owner.mode);
}

/** 🚪️ The hook of the front door: a command of the snapshot policy runs on a consistent source snapshot of the checkout (see `snapshotRunV1`); the exit code of the command, or nothing when it runs on in this process (a command outside the policy, a capture that failed, `digest` mode). */
export async function snapshotDoorV1(root:string,typed:readonly string[],operation:readonly string[],environment:NodeJS.ProcessEnv,bindFinish?:(finish:(signal?:AbortSignal)=>Promise<void>)=>void,ports:SnapshotDoorPortsV1={}):Promise<number|undefined>{
 const mode=snapshotDueV1(operation,environment),terminal=snapshotTerminalRequestOfV1(environment),inside=environment.SEMIO_SOURCE_SNAPSHOT!==undefined;
 if(terminal&&!inside&&(operation[0]!=="test-file"||mode!=="root"||!environment.SEMIO_TEST_ARTIFACT_DIR))throw Error("Snapshot terminal receipt requires a root-mode test-file snapshot and owned directory");
 if(mode===undefined)return undefined;
 if(mode==="digest"&&environment.SEMIO_SOURCE_SNAPSHOT_MODE===undefined&&environment.SEMIO_SOURCE_SNAPSHOT_FRESH!=="1"&&await ownsSourceBoundaryV1(root,operation,environment))return undefined;
 const releaseTerminal=terminal&&!inside?await reserveSnapshotTerminalV1(terminal,environment.SEMIO_TEST_ARTIFACT_DIR!):undefined;
 const controller=new AbortController(),interrupt=()=>controller.abort(Error("snapshot-cancelled"));
 process.on("SIGINT",interrupt);process.on("SIGTERM",interrupt);
 try{
  if(mode==="root"){
   const wait=ports.wait??(await import("../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts")).waitForHealthyTreeV1;
   const health=await wait({root,environment,operation:operation[0]??"",paths:operation.slice(1).filter(argument=>!argument.startsWith("-")),languages:["en","de"],signal:controller.signal,say:line=>{process.stderr.write(`[edit-health] ${line}\n`);}}).catch(()=>undefined);
   if(health==="cancelled"||controller.signal.aborted)return 130;
  }
  const outcome=await (ports.capture??snapshotRunV1)(snapshotDoorRequestV1(root,typed,operation,environment,mode,process.argv[1]??"",process.cwd()),{signal:controller.signal});
  if(outcome.kind==="inline"&&outcome.finish)bindFinish?.(outcome.finish);
  return controller.signal.aborted?130:outcome.kind==="spawned"?outcome.code:undefined;
 }catch(error){if(controller.signal.aborted)return 130;throw error;}
 finally{process.off("SIGINT",interrupt);process.off("SIGTERM",interrupt);await releaseTerminal?.();}
}
