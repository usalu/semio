import{currentAgentSessionV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🪪️agent-sessions/🟦️.ts";
import type{ClaimDirectoriesV1}from"../../../../../../../🔨️modules/📁️filesystem/🏷️file-claims/🟦️.ts";
import{claimAgentNameV1,claimStoreV1,claimWarningLinesV1}from"../../🏷️claims/🟦️.ts";

/** 🔌️ What the claim check of a landing reads besides the checkout: the claims folders and the agent name of the session; tests replace both. */
export type LandClaimsPortV1=Readonly<{directories?:ClaimDirectoriesV1;agent?:string}>;

/** 🛎️ The warning lines of a landing: one for every path of the changeset that another live agent claimed (`repo claim`), naming the holder, how long it holds, its ticket and note. The landing lane and the agent of the session are the caller's own names, so the claims of the agent that lands are no warning. The check only reads claims; a landing is never refused, delayed or changed by it, and a claims folder that cannot be read is one line.
 * @see ../../🏷️claims/🟦️.ts
 * @see ./🧪️tests/🟦️.ts */
export async function landClaimLinesV1(root:string,environment:NodeJS.ProcessEnv,lane:string,paths:readonly string[],language:"en"|"de",nowMs:number,port:LandClaimsPortV1={}):Promise<readonly string[]>{
 let session=port.agent;
 if(session===undefined)try{session=currentAgentSessionV1({environment}).agent.id;}catch{session=undefined;}
 const own=[...new Set([claimAgentNameV1(lane),...session===undefined?[]:[claimAgentNameV1(session)]])];
 return claimWarningLinesV1(port.directories??await claimStoreV1(root,environment),own,paths,language,nowMs);
}
