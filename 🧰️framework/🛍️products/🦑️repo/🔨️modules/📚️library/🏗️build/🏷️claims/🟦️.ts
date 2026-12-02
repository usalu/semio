import{readFileSync,statSync}from"node:fs";
import{isAbsolute,relative,resolve,sep}from"node:path";
import{machinePathV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import{bindCatalogV1,handleTextV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{FILE_CLAIMS_POLICY_V1,checkClaimV1,claimDirectoriesV1,claimVerdictTextV1,listClaimsV1,normalizeClaimPathV1,readClaimEventsV1,validClaimAgentV1,type ClaimDirectoriesV1,type ClaimEventV1,type ClaimStateV1,type ClaimV1}from"../../../../../../🔨️modules/📁️filesystem/🏷️file-claims/🟦️.ts";
import{storeGateV1}from"../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🏷️ The subcommands, options and limits of `repo claim` and of the claim check of `repo land`.
 * @see ./🧬️schema/🔣️.json */
export const CLAIM_COMMAND_POLICY_V1=schema.definitions.Policy.const;
/** 🗣️ The bilingual texts of `repo claim`. */
export const CLAIM_COMMAND_TEXTS_V1=bindCatalogV1("claim-command",schema.definitions.Messages.const);
export type ClaimCommandLanguageV1="en"|"de";

const ORIGIN=/^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/u;

/** 🪪️ The claim name of an agent: every character a name does not allow becomes `_`, leading characters that are no letter or digit are cut, at most 40 characters; the fallback name when nothing is left. A session id, a lane id and a client name all become valid names. */
export function claimAgentNameV1(raw:string):string{
 const cleaned=raw.replace(/[^A-Za-z0-9._-]/gu,"_").replace(/^[^A-Za-z0-9]+/u,"").slice(0,CLAIM_COMMAND_POLICY_V1.agentMaximumLength);
 return validClaimAgentV1(cleaned)?cleaned:CLAIM_COMMAND_POLICY_V1.fallbackAgent;
}

/** 🎫️ The ticket the calling agent works in (`SEMIO_TICKET_DIR`): the folder below `🎫️tickets/` with slashes, else the last two segments; `undefined` without the variable. */
export function claimTicketV1(environment:Readonly<Record<string,string|undefined>>):string|undefined{
 const raw=environment[CLAIM_COMMAND_POLICY_V1.ticketEnvironment];
 if(raw===undefined||raw==="")return undefined;
 const text=raw.split("\\").join("/").replace(/\/+$/u,""),at=text.lastIndexOf(CLAIM_COMMAND_POLICY_V1.ticketRoot);
 return(at>=0?text.slice(at+CLAIM_COMMAND_POLICY_V1.ticketRoot.length):text.split("/").slice(-2).join("/")).slice(0,200)||undefined;
}

/** 📍️ The folders of the claims of this checkout: the store and the origin of the replica (`SEMIO_FLEET_STORE_ROOT`, `SEMIO_FLEET_ORIGIN`, else `machine.json`) so agents on other machines see them; the local folder without a fleet store (below the machine state root when the machine declares one) and, with `skipped` naming why in both languages, when the store does not answer the gate (settled here, at most its deadline, before any synchronous touch).
 * @see ../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts */
export async function claimStoreV1(root:string,environment:Readonly<Record<string,string|undefined>>):Promise<ClaimDirectoriesV1>{
 let machine:{originId?:unknown;storeRoot?:unknown}={};
 try{machine=JSON.parse(readFileSync(machinePathV1(root,".cache","f","machine.json"),"utf8")) as typeof machine;}catch{}
 const text=(value:unknown):string|undefined=>typeof value==="string"&&value!==""?value:undefined,origin=text(environment.SEMIO_FLEET_ORIGIN)??text(machine.originId),store=text(environment.SEMIO_FLEET_STORE_ROOT)??text(machine.storeRoot);
 if(store!==undefined)await storeGateV1.settle(store);
 const directories=claimDirectoriesV1({root,environment:store===undefined?{}:{SEMIO_FLEET_STORE_ROOT:store},...origin!==undefined&&ORIGIN.test(origin)?{origin}:{}});
 if(store!==undefined&&origin!==undefined&&ORIGIN.test(origin)&&directories.skipped===undefined)return directories;
 const local=machinePathV1(root,...FILE_CLAIMS_POLICY_V1.localDirectory);
 return Object.freeze({write:local,read:Object.freeze([local]),...directories.skipped===undefined?{}:{skipped:directories.skipped}});
}

/** 🧭️ The claim form of a path the caller typed: relative to the working directory or absolute, inside the checkout, a folder (an existing directory or a trailing slash) with a trailing slash; `undefined` for a path outside the checkout or one the claims refuse. */
export function claimPathFromInputV1(root:string,cwd:string,input:string):string|undefined{
 const absolute=resolve(isAbsolute(input)?input:resolve(cwd,input)),inside=relative(resolve(root),absolute);
 if(inside===""||inside.startsWith("..")||isAbsolute(inside))return undefined;
 const text=inside.split(sep).join("/");
 let folder=/[\\/]$/u.test(input);
 if(!folder)try{folder=statSync(absolute).isDirectory();}catch{}
 return normalizeClaimPathV1(folder?text+"/":text);
}

/** 🗺️ What the newest claim event of a holder says about one live claim: ticket and note. */
export function claimFactsV1(events:readonly ClaimEventV1[],claim:ClaimV1):Readonly<{sinceMs:number;ticket?:string;note?:string}>{
 const mine=events.filter(event=>event.kind==="claimed"&&event.agent===claim.agent&&event.path===claim.path).sort((left,right)=>right.atMs-left.atMs)[0];
 return{sinceMs:claim.sinceMs,...mine?.ticket===undefined?{}:{ticket:mine.ticket},...mine?.note===undefined?{}:{note:mine.note}};
}

/** 📜️ The text of one live claim for the list: path, holder, minutes, ticket and note. */
export function claimRowTextV1(claim:ClaimV1,events:readonly ClaimEventV1[],nowMs:number,language:ClaimCommandLanguageV1):string{
 const facts=claimFactsV1(events,claim),text=(key:string,values:Record<string,string|number>)=>handleTextV1(CLAIM_COMMAND_TEXTS_V1,key,language,values);
 return text("list.row",{path:claim.path,agent:claim.agent,minutes:Math.max(0,Math.floor((nowMs-claim.sinceMs)/60000)),ticket:facts.ticket===undefined?"":` (${facts.ticket})`,note:facts.note===undefined?"":`: ${facts.note}`});
}

/** ⚠️ The warning lines for a set of paths that are about to be landed or edited by `own`: one line for every path a live claim of another agent overlaps, naming the holder, how long it holds, the ticket and the note; claims of the own names are no conflict. A claims folder that cannot be read is one line, never an error: a warning never stops a landing. */
export function claimWarningLinesV1(directories:ClaimDirectoriesV1,own:readonly string[],paths:readonly string[],language:ClaimCommandLanguageV1,nowMs:number=Date.now()):readonly string[]{
 const text=(key:string,values:Record<string,string|number>={})=>handleTextV1(CLAIM_COMMAND_TEXTS_V1,key,language,values);
 const skipped=directories.skipped===undefined?[]:[text("store.skipped",{reason:directories.skipped[language]})];
 let events:readonly ClaimEventV1[],state:ClaimStateV1;
 try{events=readClaimEventsV1(directories.read).events;state=listClaimsV1(directories,nowMs);}catch{return[...skipped,text("land.unreadable")];}
 const foreign:ClaimStateV1={claims:state.claims.filter(claim=>!own.includes(claim.agent)),conflicts:[]},lines:string[]=[...skipped];
 for(const raw of paths){
  const path=normalizeClaimPathV1(raw);
  if(path===undefined)continue;
  const verdict=checkClaimV1(foreign,own[0]??CLAIM_COMMAND_POLICY_V1.fallbackAgent,path);
  if(verdict.granted)continue;
  const held=foreign.claims.find(claim=>claim.agent===verdict.holder&&claim.path===verdict.heldPath);
  lines.push(text("land.held",{text:claimVerdictTextV1(verdict,{nowMs,...held===undefined?{}:claimFactsV1(events,held)},language)}));
 }
 return Object.freeze(lines);
}
