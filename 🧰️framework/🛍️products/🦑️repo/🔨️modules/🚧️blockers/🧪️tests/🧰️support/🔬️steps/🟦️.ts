import {BlockerError,Blockers,CATEGORIES,DECISIONS,PRIORITIES,SEVERITIES,STATUSES,SUGGESTION_KINDS,SUGGESTION_SCOPES,type Blocker,type ListQuery,type Warning} from "../../../🟦️.ts";

type Step=Record<string,any>;
const text=(step:Step,key:string):string|undefined=>typeof step[key]==="string"?step[key]:undefined;
const parsed=(step:Step,key:string,vocabulary:readonly string[]):string|undefined=>typeof step[key]==="string"&&vocabulary.includes(step[key])?step[key]:undefined;
const needed=<T>(value:T|undefined,field:string):T=>value??((()=>{throw BlockerError.required(field);})());

/** 🔎️ The list filter a scenario query states. */
export const listQuery=(filter:Step):ListQuery=>({
 ...Array.isArray(filter.status)?{status:filter.status.filter((item:unknown)=>typeof item==="string"&&STATUSES.includes(item))}:{},
 ...parsed(filter,"category",CATEGORIES)===undefined?{}:{category:filter.category},
 ...text(filter,"origin")===undefined?{}:{origin:filter.origin},
 ...Number.isInteger(filter.limit)&&filter.limit>=0?{limit:filter.limit}:{},
});

/** 📚️ The ids and scores of ranked rows. */
export const ranked=(rows:readonly Blocker[]):{ids:string[];scores:number[]}=>({ids:rows.map(row=>row.id),scores:rows.map(row=>row.score)});

/** 🚨️ The origin and sequence of every warning, the part of a warning both implementations agree on. */
export const located=(warnings:readonly Warning[]):{origin:string;sequence:number}[]=>warnings.map(warning=>({origin:warning.origin,sequence:warning.sequence}));

function attempt(root:string,step:Step):Record<string,unknown>{
 const handle=new Blockers(root,text(step,"origin")??"");
 const operation=text(step,"op")??"";
 if(operation==="append")return {ok:true,sequence:handle.appendRaw(text(step,"kind")??"",step.data)};
 const common={agent:text(step,"agent")??"",at:Number.isInteger(step.at)?step.at as number:undefined,client:text(step,"client"),llm:text(step,"llm")};
 const blocker=text(step,"blocker")??"";
 if(operation==="report"){
  const suggestion=step.suggestion,valid=suggestion!==null&&typeof suggestion==="object"&&typeof suggestion.summary==="string"&&SUGGESTION_KINDS.includes(suggestion.kind)&&SUGGESTION_SCOPES.includes(suggestion.scope);
  const request={...common,summary:text(step,"summary")??"",category:needed(parsed(step,"category",CATEGORIES),"category"),severity:needed(parsed(step,"severity",SEVERITIES),"severity"),suggestion:needed(valid?suggestion:undefined,"suggestion"),detail:text(step,"detail"),area:text(step,"area"),ticket:text(step,"ticket"),goal:text(step,"goal"),evidence:Array.isArray(step.evidence)?step.evidence.filter((item:unknown):item is string=>typeof item==="string"):[]};
  const outcome=handle.report(request);
  return {ok:true,confirmedExisting:outcome.confirmedExisting,blocker:outcome.blocker,similar:outcome.similar.map(row=>row.id)};
 }
 if(operation==="confirm")return {ok:true,blocker:handle.confirm({...common,blocker,note:text(step,"note"),ticket:text(step,"ticket")})};
 if(operation==="triage")return {ok:true,blocker:handle.triage({...common,blocker,decision:needed(parsed(step,"decision",DECISIONS),"decision"),priority:parsed(step,"priority",PRIORITIES),duplicateOf:text(step,"duplicateOf"),ticket:text(step,"ticket"),note:text(step,"note")})};
 return {ok:true,blocker:handle.resolve({...common,blocker,resolution:text(step,"resolution")??"",ticket:text(step,"ticket")})};
}

/** ▶️ Applies one step as the origin it names; a refusal answers `{"ok": false, "error": <key>}`. */
export function runStep(root:string,step:Step):Record<string,unknown>{
 try{return attempt(root,step);}catch(error){if(error instanceof BlockerError)return {ok:false,error:error.key};throw error;}
}
