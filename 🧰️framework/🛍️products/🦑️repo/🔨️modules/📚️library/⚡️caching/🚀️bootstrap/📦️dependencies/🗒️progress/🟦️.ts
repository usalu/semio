import{readFileSync,renameSync,writeFileSync}from"node:fs";

/** 🔑️ Names the file into which a provisioning run writes what it is doing, for the process that started it. */
export const DEPENDENCY_PROGRESS_VARIABLE_V1="SEMIO_DEPENDENCY_PROGRESS";
const MAXIMUM_CHARACTERS=400;

/** 🗒️ Replaces the noted step with one finished, localized line; best effort, because a lost note must never fail a run.
 * @see ./🧪️tests/🟦️.ts */
export function noteDependencyProgressV1(line:string,environment:Readonly<Record<string,string|undefined>>=process.env):void{
 const file=environment[DEPENDENCY_PROGRESS_VARIABLE_V1],text=line.replace(/\s+/gu," ").trim().slice(0,MAXIMUM_CHARACTERS);
 if(!file||!text)return;
 try{writeFileSync(file+".tmp",text);renameSync(file+".tmp",file);}catch{}
}

/** 👓️ The step a run noted last, or nothing while it has noted none. */
export function readDependencyProgressV1(file:string):string|undefined{
 try{return readFileSync(file,"utf8")||undefined;}catch{return undefined;}
}
