/** 🦀️ Asks cargo for the workspaces a stage touches before anything is compiled, and tells a manifest the stage broke from one the live tree already has broken.
 * @see ../🟦️.ts `landRunGatesV1` */
import {existsSync,realpathSync} from "node:fs";
import {join,posix} from "node:path";
import {machinePathV1,machineStateDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {CARGO_LAND_OVERLAY_VARIABLE_V1} from "../../../../🗂️workspaces/🦀️cargo/🟦️.ts";
import {healthEnvironmentV1} from "../../../🏥️compile-health/🏠️environment/🟦️.ts";
import rust from "../../../🦀️rust-change/🔣️.json" with {type:"json"};
import {landSpawnWaitV1} from "../../🪟️overlay/🟦️.ts";
import {landLiveTextV1} from "../../📖️live-read/🟦️.ts";

/** 📨️ What one `cargo metadata` run answered; `status` null when it gave none. */
export type LandWorkspaceAnswerV1=Readonly<{status:number|null;output:string}>;
/** ⚖️ `caused` by the stage, `live-red` (the live tree fails the same way), or `unverified` (cargo gave no answer about a manifest). */
export type LandWorkspaceVerdictV1="passed"|"caused"|"live-red"|"unverified";
/** 🔌️ Runs `command` for the workspace manifest of `directory` in the overlay or on the live tree. */
export type LandWorkspacePortV1=(request:Readonly<{root:string;overlay:string;tree:"overlay"|"live";directory:string;command:readonly string[];signal:AbortSignal}>)=>Promise<LandWorkspaceAnswerV1>;
/** 🧾️ The answer about one workspace: the missing or broken manifest and the manifest that names it (`-` when cargo names none), both tree-relative, and the last line of cargo's error. */
export type LandWorkspaceRowV1=Readonly<{directory:string;verdict:LandWorkspaceVerdictV1;manifest:string;by:string;reason:string}>;

/** 🗂️ The workspace folders (tree-relative, `""` for the root) above the written and deleted paths. */
export function landWorkspacesV1(overlay:string,paths:readonly string[]):readonly string[]{
 const workspace=(directory:string):boolean=>{const manifest=join(overlay,directory,"Cargo.toml");return existsSync(manifest)&&/^\s*\[workspace[\].]/mu.test(landLiveTextV1(manifest));};
 return Object.freeze([...new Set(paths.map(path=>{let directory=posix.dirname(path);while(directory!=="."&&!workspace(directory))directory=posix.dirname(directory);return directory==="."?"":directory;}))].sort());
}

/** 🔎️ The manifest cargo's error names, the workspace or package that names that one, and the whole error, all free of the tree they were read in. */
export function landWorkspaceErrorV1(output:string,trees:readonly string[]):Readonly<{manifest?:string;by?:string;reason:string;signature:string}>{
 let text=output;
 for(const tree of [...trees].sort((left,right)=>right.length-left.length))text=text.split(tree.replace(/\/+$/u,"")+"/").join("");
 const lines=text.split("\n").map(line=>line.trim()).filter(Boolean),from=lines.findIndex(line=>line.startsWith("error")),error=lines.slice(Math.max(0,from)),signature=error.join("\n");
 const member=/manifest for workspace member `([^`]+)`/u.exec(signature)?.[1],manifest=[...signature.matchAll(/`([^`]*Cargo\.toml)`/gu)].at(-1)?.[1]??(member===undefined?undefined:member+"/Cargo.toml");
 const by=/referenced by workspace at `([^`]+)`/u.exec(signature)?.[1]??/as a dependency of package `[^`]*\(([^)`]+)\)`/u.exec(signature)?.[1];
 return {...manifest===undefined?{}:{manifest},...by===undefined?{}:{by},reason:error.at(-1)??"",signature};
}

/** ⚖️ The verdict of one workspace: a failure that names a manifest is `caused` unless the live tree answers the same error; without an answer on either side it is `unverified`. */
export function landWorkspaceVerdictV1(overlay:LandWorkspaceAnswerV1,live:LandWorkspaceAnswerV1|undefined,trees:Readonly<{overlay:readonly string[];live:readonly string[]}>):LandWorkspaceVerdictV1{
 if(overlay.status===0)return "passed";
 const mine=landWorkspaceErrorV1(overlay.output,trees.overlay);
 if(overlay.status===null||mine.manifest===undefined||live===undefined||live.status===null)return "unverified";
 if(live.status===0)return "caused";
 const theirs=landWorkspaceErrorV1(live.output,trees.live);
 return theirs.manifest===undefined?"unverified":theirs.signature===mine.signature?"live-red":"caused";
}

/** 🚪️ Asks every touched workspace, the live tree only after a failure, each run within `milliseconds`; the worst answer is the verdict. */
export async function landWorkspaceCheckV1(input:Readonly<{root:string;overlay:string;directories:readonly string[];command:readonly string[];milliseconds:number;port:LandWorkspacePortV1;signal?:AbortSignal}>):Promise<Readonly<{verdict:LandWorkspaceVerdictV1;rows:readonly LandWorkspaceRowV1[]}>>{
 const real=(path:string):readonly string[]=>{try{return [path,realpathSync(path)];}catch{return [path];}},trees={overlay:real(input.overlay),live:real(input.root)},rows:LandWorkspaceRowV1[]=[];
 const ask=async(tree:"overlay"|"live",directory:string):Promise<LandWorkspaceAnswerV1>=>{
  const limit=AbortSignal.timeout(input.milliseconds),signal=input.signal===undefined?limit:AbortSignal.any([input.signal,limit]),silent=(error:unknown):LandWorkspaceAnswerV1=>({status:null,output:String((error as Error)?.message??error)});
  return Promise.race([input.port({root:input.root,overlay:input.overlay,tree,directory,command:input.command,signal}).catch(silent),new Promise<LandWorkspaceAnswerV1>(accept=>signal.addEventListener("abort",()=>accept(silent(signal.reason)),{once:true}))]);
 };
 for(const directory of input.directories){
  const mine=await ask("overlay",directory),live=mine.status===0||mine.status===null?undefined:await ask("live",directory),verdict=landWorkspaceVerdictV1(mine,live,trees),error=landWorkspaceErrorV1(mine.output,trees.overlay);
  rows.push({directory,verdict,manifest:error.manifest??posix.join(directory,"Cargo.toml"),by:error.by??"-",reason:error.reason});
 }
 return {verdict:(["caused","live-red","unverified"] as const).find(worst=>rows.some(row=>row.verdict===worst))??"passed",rows};
}

/** ⚙️ The default port: the command through the `repo cargo` door of the landing, no compile. */
export const landWorkspaceCargoV1:LandWorkspacePortV1=async request=>{
 const {rustDoorV1}=await import("../../../🦀️rust-change/🚦️gate/🟦️.ts"),tree=request.tree==="live"?request.root:request.overlay,door=rustDoorV1({root:request.root,overlay:tree}),bound=healthEnvironmentV1(process.env);
 return landSpawnWaitV1(bound[rust.gate.binaryVariable]??"repo",[...request.command,"--manifest-path",join(tree,request.directory,"Cargo.toml")],{cwd:door.cwd,signal:request.signal,environment:{...bound,SEMIO_WORKSPACE_ROOT:door.root,SEMIO_MACHINE_STATE_DIRECTORY:machineStateDirectoryV1()??machinePathV1(request.root,".cache"),...door.kind==="live"?{[CARGO_LAND_OVERLAY_VARIABLE_V1]:tree}:{}}});
};
