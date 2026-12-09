import {statSync} from "node:fs";
import {isAbsolute} from "node:path";

/** 🏠️ The name of the variable through which the trampoline tells the sealed door which checkout it was started for. */
export const SEALED_WORKSPACE_ROOT_VARIABLE_V1="SEMIO_SEALED_WORKSPACE_ROOT";

/** 🏠️ The checkout a sealed door works on. The captured snapshot names the root it was captured from (`proof.root`), which is the checkout that owns the store; a command that runs in another checkout of the same store, such as a source snapshot lane, must read and resolve against its own, so the trampoline names it (`SEMIO_SEALED_WORKSPACE_ROOT`) and the door takes it when it is an existing absolute directory, else the captured root. The code that runs stays the sealed snapshot either way; only the tree the command operates on differs.
 * @see ../🚦️trampoline/🟦️.ts (sets it), ../🚪️entry/🟦️.ts (reads it), ../🧪️tests/🏠️workspace/🟦️.ts */
export function sealedWorkspaceRootV1(capturedRoot:string,environment:Readonly<Record<string,string|undefined>>=process.env):string{
 const named=environment[SEALED_WORKSPACE_ROOT_VARIABLE_V1];
 if(named===undefined||named===""||!isAbsolute(named))return capturedRoot;
 try{return statSync(named).isDirectory()?named:capturedRoot;}catch{return capturedRoot;}
}
