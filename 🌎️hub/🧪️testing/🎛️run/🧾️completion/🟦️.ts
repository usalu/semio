import schema from "./🧬️schema/🔣️.json";
export const CAD_ROOT_COMPLETION_MARKER_V1=schema.definitions.Protocol.const.completionMarker;
export const SIGNED_ORIGINAL_COMPLETION_MARKER_V1=schema.definitions.Protocol.const.signedOriginalCompletionMarker;
/** 🔢️ Counts complete marker lines across chunks without retaining partial lines. */
function completionCounterV1(marker:string){
 let length=0,matches=true,count=0,finished=false;
 const line=(newline:boolean)=>{if(matches&&(length===marker.length||newline&&length===marker.length+1))count++;length=0;matches=true;};
 return Object.freeze({write(text:string){if(finished)throw Error("Completed marker counter required");for(let i=0;i<text.length;i++){const char=text[i]!;if(char==="\n"){line(true);continue;}if(length<marker.length){if(char!==marker[length])matches=false;}else if(length!==marker.length||char!=="\r")matches=false;length=Math.min(length+1,marker.length+2);}},finish(){if(!finished){if(length)line(false);finished=true;}return count;}});
}
/** 🔢️ Counts exact CAD completion lines. */
export function createCadRootCompletionCounterV1(){return completionCounterV1(CAD_ROOT_COMPLETION_MARKER_V1);}
/** 🔢️ Counts exact signed Original completion lines. */
export function createSignedOriginalCompletionCounterV1(){return completionCounterV1(SIGNED_ORIGINAL_COMPLETION_MARKER_V1);}
/** 🔐️ Requires one completed signed Original scenario. */
export function requireSignedOriginalCompletionCountV1(count:number):void{if(count!==1)throw Error("Exactly one completed signed Layout Original test required");}
/** 🧭️ Keeps independently authorized Hub scenarios separate. */
export function requireCompatibleHubSignedSelectionV1(signed:boolean,owned:boolean):void{if(signed&&owned)throw Error("Signed Layout and owned CAD require separate test selections");}
/** 🔐️ Refuses a skipped or duplicated authenticated CAD scenario. */
export function requireCadRootCompletionCountV1(count:number):void{if(count!==1)throw Error("Exactly one completed authenticated CAD root test required");}
/** 🧾️ Refuses a skipped or duplicated authenticated CAD scenario. */
export function requireCadRootCompletionV1(output:string):void {
 const counter=createCadRootCompletionCounterV1();counter.write(output);requireCadRootCompletionCountV1(counter.finish());
}
/** 🏁️ Emits one completion only after the actual owned operation succeeds. */
export async function completeOwnedCadRootV1(run:()=>Promise<void>,write:(line:string)=>void):Promise<void>{await run();const line=CAD_ROOT_COMPLETION_MARKER_V1+"\n";requireCadRootCompletionV1(line);write(line);}

