import {randomBytes} from "node:crypto";
import {validateJsonSchemaSubset} from "../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🎚️ The limits and timings of the agent mesh. */
export const AGENT_MESH_V1=Object.freeze(schema.definitions.Policy.const);
/** 🗣️ The two languages of every text; neither is assumed. */
export type AgentMeshLanguageV1="en"|"de";
export type AgentAddressV1=Readonly<{origin:string;session:string|null}>;
export type AgentMessageV1=Readonly<{version:1;kind:"message";id:string;from:AgentAddressV1;to:AgentAddressV1;issuedAtMs:number;expiresAtMs:number;replyTo?:string|null;text:string}>;
export type AgentReceiptV1=Readonly<{version:1;kind:"delivered"|"read";command:string;sender:string;by:string;session:string|null;atMs:number}>;
export type AgentSessionEntryV1=Readonly<{id:string;client:"claude"|"codex"|"agy"|"cursor"|"other";title:string|null;state:"working"|"idle";folder:string|null;lastActivityMs:number}>;
export type AgentDirectoryV1=Readonly<{version:1;origin:string;atMs:number;sessions:readonly AgentSessionEntryV1[]}>;

/** 💬️ One text of the mesh in one language with its values filled in. */
export const agentMeshTextV1=(language:AgentMeshLanguageV1,key:keyof typeof schema.definitions.Texts.const.en,values:Readonly<Record<string,string|number>>={}):string=>schema.definitions.Texts.const[language][key].replace(/\{(\w+)\}/gu,(all,name:string)=>String(values[name]??all));
/** 🌍️ One text in both languages. */
export const agentMeshBothV1=(key:keyof typeof schema.definitions.Texts.const.en,values:Readonly<Record<string,string|number>>={}):string=>`${agentMeshTextV1("en",key,values)}\n${agentMeshTextV1("de",key,values)}`;

/** 🛂️ Names the first way a value breaks a definition of the schema, or nothing. */
export function agentMeshProblemV1(definition:"MessageEnvelope"|"ReceiptEnvelope"|"DirectoryEnvelope",value:unknown):string|undefined{
 const [first]=validateJsonSchemaSubset({$ref:`#/definitions/${definition}`},value,schema as never);
 return first===undefined?undefined:JSON.stringify(first);
}

/** 🖋️ The text a record is signed over: keys sorted, absent values left out. */
export const agentMeshCanonicalV1=(value:unknown):string=>value===null||typeof value!=="object"?JSON.stringify(value):Array.isArray(value)?`[${value.map(agentMeshCanonicalV1).join(",")}]`:`{${Object.keys(value).filter(key=>(value as Record<string,unknown>)[key]!==undefined).sort().map(key=>`${JSON.stringify(key)}:${agentMeshCanonicalV1((value as Record<string,unknown>)[key])}`).join(",")}}`;

/** 🆕️ A message with a fresh id; the lifetime is capped. */
export function agentMessageV1(input:Readonly<{from:AgentAddressV1;to:AgentAddressV1;text:string;nowMs:number;lifetimeMs?:number;replyTo?:string;id?:string}>):AgentMessageV1{
 const lifetime=Math.min(Math.max(1000,input.lifetimeMs??AGENT_MESH_V1.defaultLifetimeMs),AGENT_MESH_V1.maximumLifetimeMs);
 return Object.freeze({version:1,kind:"message",id:input.id??randomBytes(8).toString("hex"),from:input.from,to:input.to,issuedAtMs:input.nowMs,expiresAtMs:input.nowMs+lifetime,replyTo:input.replyTo??null,text:input.text});
}

/** 🚪️ Whether a machine takes a message found in the folder of `folder`, and if not why. The signature is checked separately. */
export function admitAgentMessageV1(message:AgentMessageV1,folder:string,self:string,nowMs:number):"take"|"other"|"foreign"|"future"|"expired"|"lifetime"{
 if(message.from.origin!==folder)return "foreign";
 if(message.to.origin!==self&&message.to.origin!=="all")return "other";
 if(message.issuedAtMs>nowMs+AGENT_MESH_V1.skewMs)return "future";
 if(message.expiresAtMs<=nowMs)return "expired";
 return message.expiresAtMs-message.issuedAtMs>AGENT_MESH_V1.maximumLifetimeMs?"lifetime":"take";
}

/** 📬️ Whether a message of the local mailbox concerns a reader: addressed to it or to everyone on the machine, not written by itself, not expired. */
export const agentMessageForV1=(message:AgentMessageV1,self:string,reader:string,nowMs:number):boolean=>message.expiresAtMs>nowMs&&(message.to.session===null||message.to.session===reader)&&!(message.from.origin===self&&message.from.session===reader);

/** 🧱️ The only form in which a message reaches an agent: a fixed statement that it is information, then every line of the content behind a bar with markup characters escaped, so that the content can neither close the block nor imitate the frame. */
export function frameAgentMessageV1(message:AgentMessageV1,language:AgentMeshLanguageV1):string{
 const safe=message.text.replace(/\r\n?|\u2028|\u2029/gu,"\n").replace(/[\u0000-\u0008\u000b-\u001f\u007f-\u009f\u200b-\u200f\u202a-\u202e\u2066-\u2069]/gu,"").replace(/&/gu,"&amp;").replace(/</gu,"&lt;").replace(/>/gu,"&gt;");
 return [agentMeshTextV1(language,"frame",{origin:message.from.origin,session:message.from.session??"-",at:new Date(message.issuedAtMs).toISOString()}),`<agent-message id="${message.id}" from="${message.from.origin}">`,...safe.split("\n").map(line=>`| ${line}`),"</agent-message>"].join("\n");
}

/** 🗺️ Splits `all`, `<origin>` or `<origin>/<session>` into an address. */
export function parseAgentAddressV1(text:string):AgentAddressV1|undefined{
 const match=/^([a-z0-9][a-z0-9-]{0,39})(?:\/([A-Za-z0-9._-]{1,64}))?$/u.exec(text);
 return match===null||match[1]==="all"&&match[2]!==undefined?undefined:{origin:match[1]!,session:match[2]??null};
}
