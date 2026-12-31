import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {BLOCKER_CONFIRM,BLOCKER_REPORT,BLOCKER_RESOLVE,BLOCKER_TRIAGE,VOCABULARIES,type ConfirmPayload,type ReportPayload,type ResolvePayload,type Stamp,type TriagePayload} from "../📐️model/🟦️.ts";
import {byBytes} from "../🔑️fingerprint/🟦️.ts";
import {validId,validOrigin} from "../🏷️origin/🟦️.ts";

export type Problem={key:string;message:string};
export type Event={kind:"report";data:ReportPayload}|{kind:"confirm";data:ConfirmPayload}|{kind:"triage";data:TriagePayload}|{kind:"resolve";data:ResolvePayload};
export type Warning={origin:string;sequence:number;kind:string;problem:Problem};
type Json=Record<string,unknown>;

const both=(key:string,english:string,german:string):Problem=>({key,message:`replay.${key}: ${english} / ${german}`});
/** 🚨️ The ways a replayed line is refused; `key` is the stable English identifier, the message English and German. */
export const problems={
 unknownKind:(kind:string)=>both("unknown-kind",`unknown event kind ${kind}`,`unbekannte Ereignisart ${kind}`),
 malformed:(detail:string)=>both("malformed",`malformed payload (${detail})`,`fehlerhafte Nutzdaten (${detail})`),
 unknownField:(field:string)=>both("unknown-field",`unknown member ${field}`,`unbekanntes Feld ${field}`),
 missingField:(field:string)=>both("missing-field",`missing member ${field}`,`fehlendes Feld ${field}`),
 invalidValue:(field:string)=>both("invalid-value",`invalid value of ${field}`,`ungültiger Wert von ${field}`),
 invalidId:(value:string)=>both("invalid-id",`"${value}" is no blocker id`,`"${value}" ist keine Blocker-ID`),
 originMismatch:(stream:string,payload:string)=>both("origin-mismatch",`payload origin ${payload} is not the stream ${stream}`,`Ursprung ${payload} der Nutzdaten ist nicht der Strom ${stream}`),
 reportId:(expected:string,found:string)=>both("report-id",`a report here has the id ${expected}, not ${found}`,`ein Bericht hat hier die ID ${expected}, nicht ${found}`),
 acceptedNeedsPriority:()=>both("accepted-needs-priority","an accepted triage needs a priority","eine angenommene Triage braucht eine Priorität"),
 duplicateNeedsTarget:()=>both("duplicate-needs-target","a duplicate triage needs duplicateOf","eine Duplikat-Triage braucht duplicateOf"),
 targetNeedsDuplicate:()=>both("target-needs-duplicate","only a duplicate triage carries duplicateOf","nur eine Duplikat-Triage trägt duplicateOf"),
 duplicateOfSelf:()=>both("duplicate-of-self","a blocker cannot duplicate itself","ein Blocker kann nicht sein eigenes Duplikat sein"),
 unknownBlocker:(id:string)=>both("unknown-blocker",`blocker ${id} is unknown`,`Blocker ${id} ist unbekannt`),
 duplicateCycle:(id:string)=>both("duplicate-cycle",`${id} would close a duplicate cycle`,`${id} würde einen Duplikat-Zyklus schließen`),
};
class Refused extends Error{
 declare readonly problem:Problem;
 constructor(problem:Problem){super(problem.message);this.problem=problem;}
}
const refuse=(problem:Problem):never=>{throw new Refused(problem);};

/** 📖️ The strings the schema declares for a definition: its property names or its required names. */
export function declared(definition:string,member:"properties"|"required"):string[]{
 const node=(schema.$defs as unknown as Record<string,Record<string,unknown>>)[definition]?.[member];
 return Array.isArray(node)?node.filter((name):name is string=>typeof name==="string"):node!==null&&typeof node==="object"?Object.keys(node):[];
}

const DEFINITIONS:Readonly<Record<string,string>>={[BLOCKER_REPORT]:"ReportPayload",[BLOCKER_CONFIRM]:"ConfirmPayload",[BLOCKER_TRIAGE]:"TriagePayload",[BLOCKER_RESOLVE]:"ResolvePayload"};
const text=(object:Json,key:string,required=false):void=>{const value=object[key];if(value===undefined?required:typeof value!=="string")refuse(problems.malformed(`${key} is no string`));};
const member=(object:Json,key:string,vocabulary?:string):void=>{
 text(object,key,true);
 if(vocabulary!==undefined&&!VOCABULARIES[vocabulary]!.includes(object[key] as string))refuse(problems.malformed(`unknown variant \`${String(object[key])}\` of ${key}`));
};
const optional=(object:Json,key:string,vocabulary?:string):void=>{if(object[key]!==undefined)member(object,key,vocabulary);};

function typedStamp(object:Json):void{
 const at=object.at;
 if(typeof at!=="number"||!Number.isInteger(at)||at<0)refuse(problems.malformed("at is no unsigned integer"));
 ["origin","agent"].forEach(key=>member(object,key));
 ["client","llm"].forEach(key=>optional(object,key));
}

function typed(kind:string,object:Json):void{
 typedStamp(object);
 member(object,"blocker");
 if(kind===BLOCKER_REPORT){
  member(object,"summary");optional(object,"detail");member(object,"category","category");member(object,"severity","severity");optional(object,"area");
  const suggestion=object.suggestion as Json|undefined;
  if(suggestion===undefined||typeof suggestion!=="object"||Array.isArray(suggestion))refuse(problems.malformed("suggestion is no object"));
  const members=suggestion as Json,unknown=Object.keys(members).sort(byBytes).find(key=>!["summary","kind","scope"].includes(key));
  if(unknown!==undefined)refuse(problems.malformed(`unknown field \`${unknown}\` of suggestion`));
  member(members,"summary");member(members,"kind","suggestion.kind");member(members,"scope","suggestion.scope");
  if(!Array.isArray(object.evidence)||object.evidence.some(item=>typeof item!=="string"))refuse(problems.malformed("evidence is no list of strings"));
  optional(object,"ticket");optional(object,"goal");member(object,"fingerprint");
 }else if(kind===BLOCKER_CONFIRM){optional(object,"note");optional(object,"ticket");}
 else if(kind===BLOCKER_TRIAGE){member(object,"decision","decision");optional(object,"priority","priority");optional(object,"duplicateOf");optional(object,"ticket");optional(object,"note");}
 else{member(object,"resolution");optional(object,"ticket");}
}

const filled=(field:string,value:string):void=>{if(value==="")refuse(problems.invalidValue(field));};
const identifier=(value:string):void=>{if(!validId(value))refuse(problems.invalidId(value));};
function stamped(stamp:Stamp):void{
 if(!validOrigin(stamp.origin))refuse(problems.invalidValue("origin"));
 filled("agent",stamp.agent);
 if(stamp.client!==undefined)filled("client",stamp.client);
 if(stamp.llm!==undefined)filled("llm",stamp.llm);
}
function triaged(payload:TriagePayload):void{
 if(payload.decision==="accepted"&&payload.priority===undefined)refuse(problems.acceptedNeedsPriority());
 if(payload.decision==="duplicate"){
  if(payload.duplicateOf===undefined)refuse(problems.duplicateNeedsTarget());
  identifier(payload.duplicateOf!);
  if(payload.duplicateOf===payload.blocker)refuse(problems.duplicateOfSelf());
 }else if(payload.duplicateOf!==undefined)refuse(problems.targetNeedsDuplicate());
}

/** 🔬️ Decodes one payload of a kind: only members the schema declares, every required member, the typed shape, the id and pattern constraints and the triage invariants; refused with a `Problem`. */
export function decode(kind:string,data:unknown):Event{
 const definition=DEFINITIONS[kind];
 if(definition===undefined)return refuse(problems.unknownKind(kind));
 if(data===null||typeof data!=="object"||Array.isArray(data))return refuse(problems.malformed("payload is no object"));
 const object=data as Json,keys=Object.keys(object).sort(byBytes),allowed=declared(definition,"properties");
 const unknown=keys.find(key=>!allowed.includes(key));
 if(unknown!==undefined)refuse(problems.unknownField(unknown));
 const missing=declared(definition,"required").find(key=>!(key in object));
 if(missing!==undefined)refuse(problems.missingField(missing));
 const empty=keys.find(key=>object[key]===null);
 if(empty!==undefined)refuse(problems.invalidValue(empty));
 typed(kind,object);
 if(kind===BLOCKER_REPORT){const payload=data as ReportPayload;stamped(payload);identifier(payload.blocker);filled("summary",payload.summary);filled("suggestion.summary",payload.suggestion.summary);if(!/^[0-9a-f]{64}$/u.test(payload.fingerprint))refuse(problems.invalidValue("fingerprint"));return {kind:"report",data:payload};}
 if(kind===BLOCKER_CONFIRM){const payload=data as ConfirmPayload;stamped(payload);identifier(payload.blocker);return {kind:"confirm",data:payload};}
 if(kind===BLOCKER_TRIAGE){const payload=data as TriagePayload;stamped(payload);identifier(payload.blocker);triaged(payload);return {kind:"triage",data:payload};}
 const payload=data as ResolvePayload;stamped(payload);identifier(payload.blocker);filled("resolution",payload.resolution);return {kind:"resolve",data:payload};
}

/** 🧭️ Decodes the payload of a line of the stream `origin` at `sequence`: the checks of {@link decode} plus the stream's own origin and the report id `<origin>-<sequence>`. */
export function gate(origin:string,sequence:number,kind:string,data:unknown):Event{
 const event=decode(kind,data);
 if(event.data.origin!==origin)refuse(problems.originMismatch(origin,event.data.origin));
 if(event.kind==="report"&&event.data.blocker!==`${origin}-${sequence}`)refuse(problems.reportId(`${origin}-${sequence}`,event.data.blocker));
 return event;
}

/** 🧪️ Runs a replay check and answers the refusal as a value instead of a throw. */
export function judge<T>(check:()=>T):{ok:true;value:T}|{ok:false;problem:Problem}{
 try{return {ok:true,value:check()};}catch(error){if(error instanceof Refused)return {ok:false,problem:error.problem};throw error;}
}

/** 🧾️ The `Warning` definition of the schema as a JSON row. */
export const warningRow=(warning:Warning):{origin:string;sequence:number;kind:string;key:string;message:string}=>({origin:warning.origin,sequence:warning.sequence,kind:warning.kind,key:warning.problem.key,message:warning.problem.message});
