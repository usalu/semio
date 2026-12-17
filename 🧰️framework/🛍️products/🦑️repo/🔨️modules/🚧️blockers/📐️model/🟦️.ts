import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const defs=schema.$defs;
/** 📐️ The closed vocabularies, read from the schema in their wire order; the sets are never retyped. @see ../🧬️schema/🔣️.json */
export const CATEGORIES:readonly string[]=defs.Category.enum;
export const SEVERITIES:readonly string[]=defs.Severity.enum;
export const SUGGESTION_KINDS:readonly string[]=defs.SuggestionKind.enum;
export const SUGGESTION_SCOPES:readonly string[]=defs.SuggestionScope.enum;
export const DECISIONS:readonly string[]=defs.Decision.enum;
export const PRIORITIES:readonly string[]=defs.Priority.enum;
export const STATUSES:readonly string[]=defs.Status.enum;
export const EVENT_KINDS:readonly string[]=defs.Record.properties.kind.enum;
export const VOCABULARIES:Readonly<Record<string,readonly string[]>>={category:CATEGORIES,severity:SEVERITIES,"suggestion.kind":SUGGESTION_KINDS,"suggestion.scope":SUGGESTION_SCOPES,decision:DECISIONS,priority:PRIORITIES,status:STATUSES};
export const BLOCKER_REPORT=EVENT_KINDS[0]!,BLOCKER_CONFIRM=EVENT_KINDS[1]!,BLOCKER_TRIAGE=EVENT_KINDS[2]!,BLOCKER_RESOLVE=EVENT_KINDS[3]!;
/** 🏋️ The score weight of each severity, keyed by the schema's severities. */
export const SEVERITY_WEIGHT:Readonly<Record<string,number>>={blocking:9,degrading:3,friction:1};

export type Suggestion={summary:string;kind:string;scope:string};
export type Stamp={at:number;origin:string;agent:string;client?:string;llm?:string};
export type ReportPayload=Stamp&{blocker:string;summary:string;detail?:string;category:string;severity:string;area?:string;suggestion:Suggestion;evidence:string[];ticket?:string;goal?:string;fingerprint:string};
export type ConfirmPayload=Stamp&{blocker:string;note?:string;ticket?:string};
export type TriagePayload=Stamp&{blocker:string;decision:string;priority?:string;duplicateOf?:string;ticket?:string;note?:string};
export type ResolvePayload=Stamp&{blocker:string;resolution:string;ticket?:string};
export type Blocker={id:string;status:string;summary:string;detail?:string;category:string;severity:string;area?:string;suggestion:Suggestion;evidence:string[];ticket?:string;goal?:string;fingerprint:string;reporters:string[];origins:string[];confirmations:number;firstAt:number;lastAt:number;decision?:string;priority?:string;duplicateOf?:string;triageTicket?:string;resolution?:string;score:number};
export type ReportRequest={agent:string;client?:string;llm?:string;at?:number;summary:string;detail?:string;category:string;severity:string;area?:string;suggestion:Suggestion;evidence?:string[];ticket?:string;goal?:string};
export type ConfirmRequest={agent:string;client?:string;llm?:string;at?:number;blocker:string;note?:string;ticket?:string};
export type TriageRequest={agent:string;client?:string;llm?:string;at?:number;blocker:string;decision:string;priority?:string;duplicateOf?:string;ticket?:string;note?:string};
export type ResolveRequest={agent:string;client?:string;llm?:string;at?:number;blocker:string;resolution:string;ticket?:string};
export type ReportOutcome={blocker:Blocker;confirmedExisting:boolean;similar:Blocker[]};
export type ListQuery={status?:readonly string[];category?:string;origin?:string;limit?:number};

/** ⚠️ Every way a blocker command or query refuses: `key` is the stable English identifier, the message is English and German, and `store` carries the events store error. */
export class BlockerError extends Error{
 readonly key:string;
 constructor(key:string,message:string){super(`blocker.${key}: ${message}`);this.name="BlockerError";this.key=key;}
 static required(field:string){return new BlockerError("required",`${field} is required / ${field} ist erforderlich`);}
 static unknown(field:string,value:string,allowed:readonly string[]){const list=allowed.join(", ");return new BlockerError("unknown",`unknown ${field} "${value}", one of: ${list} / unbekannter Wert "${value}" für ${field}, erlaubt: ${list}`);}
 static origin(value:string){return new BlockerError("invalid-origin",`"${value}" is no origin, expected ^[a-z][a-z0-9-]{0,63}$ / "${value}" ist kein Ursprung, erwartet ^[a-z][a-z0-9-]{0,63}$`);}
 static notFound(value:string){return new BlockerError("not-found",`blocker ${value} not found / Blocker ${value} nicht gefunden`);}
 static alreadyResolved(value:string){return new BlockerError("already-resolved",`blocker ${value} is already resolved / Blocker ${value} ist bereits gelöst`);}
 static invalidDuplicate(value:string){return new BlockerError("invalid-duplicate",`"${value}" cannot be the duplicate target (unknown, itself or a cycle) / "${value}" kann nicht das Duplikatziel sein (unbekannt, es selbst oder ein Zyklus)`);}
 static cancelled(){return new BlockerError("cancelled","cancelled / abgebrochen");}
 static store(error:unknown){return new BlockerError("store",error instanceof Error?error.message:String(error));}
}

/** 🔤️ A vocabulary value of the wire spelling; a value outside the set is refused with the allowed list. */
export function vocabulary(field:string,value:string):string{
 const allowed=VOCABULARIES[field]!;
 if(!allowed.includes(value))throw BlockerError.unknown(field,value,allowed);
 return value;
}
