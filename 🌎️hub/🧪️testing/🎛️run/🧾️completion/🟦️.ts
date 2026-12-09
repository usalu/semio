import schema from "./🧬️schema/🔣️.json";
export const CAD_ROOT_COMPLETION_MARKER_V1=schema.definitions.Protocol.const.completionMarker;
/** 🔢️ Counts complete marker lines across chunks without retaining partial lines. */
export function createCadRootCompletionCounterV1(){
 let length=0,matches=true,count=0,finished=false;
 const line=(newline:boolean)=>{if(matches&&(length===CAD_ROOT_COMPLETION_MARKER_V1.length||newline&&length===CAD_ROOT_COMPLETION_MARKER_V1.length+1))count++;length=0;matches=true;};
 return Object.freeze({write(text:string){if(finished)throw Error("Completed marker counter required");for(let i=0;i<text.length;i++){const char=text[i]!;if(char==="\n"){line(true);continue;}if(length<CAD_ROOT_COMPLETION_MARKER_V1.length){if(char!==CAD_ROOT_COMPLETION_MARKER_V1[length])matches=false;}else if(length!==CAD_ROOT_COMPLETION_MARKER_V1.length||char!=="\r")matches=false;length=Math.min(length+1,CAD_ROOT_COMPLETION_MARKER_V1.length+2);}},finish(){if(!finished){if(length)line(false);finished=true;}return count;}});
}
/** 🔐️ Refuses a skipped or duplicated authenticated CAD scenario. */
export function requireCadRootCompletionCountV1(count:number):void{if(count!==1)throw Error("Exactly one completed authenticated CAD root test required");}
/** 🧾️ Refuses a skipped or duplicated authenticated CAD scenario. */
export function requireCadRootCompletionV1(output:string):void {
 const counter=createCadRootCompletionCounterV1();counter.write(output);requireCadRootCompletionCountV1(counter.finish());
}
/** 🏁️ Emits one completion only after the actual owned operation succeeds. */
export async function completeOwnedCadRootV1(run:()=>Promise<void>,write:(line:string)=>void):Promise<void>{await run();const line=CAD_ROOT_COMPLETION_MARKER_V1+"\n";requireCadRootCompletionV1(line);write(line);}

