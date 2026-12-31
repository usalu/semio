/** 🤝️ The JSON line protocol between the light stdio front and its preparer, and the claim both take through the lease module. */
import type {McpModelHeadV1} from "../../📦️component-models/🔖️head/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../📦️packages/🟦️typescript/🧬️schema/🟦️.ts";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {mcpPublishedExecutableV1} from "../../📦️component-models/🔖️head/🟦️.ts";
import {acquireResourceLease,type ResourceLease} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import type {PublishedCargoExecutableReceiptV1} from "@semio-tech/process/cargo-test";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

export {readMcpModelHeadStampV1,type McpModelHeadV1} from "../../📦️component-models/🔖️head/🟦️.ts";

export const MCP_FRONT_POLICY_V1=schema.definitions.Policy.const;
export const MCP_FRONT_TEXTS_V1=schema.definitions.Texts.const;

/** 🔐️ One shared lease claim the prepared server reads under. */
export type McpClaimV1=Readonly<{directory:string;resource:string;mode:"shared"}>;
/** 🔎️ What the preparing process knows about the server it hands over beyond command, arguments and environment. */
export type McpPublicationFactsV1=Readonly<{copy:boolean;fingerprint:string;heads:readonly McpModelHeadV1[];watch?:string;receipt?:PublishedCargoExecutableReceiptV1;catalog?:Readonly<{sourceDigest:string;catalogRoot:string}>;snapshot?:Readonly<{workspace:string;id:string}>}>;
/** 📦️ Everything the front needs to start the native server without the preparer. */
export type McpPayloadV1=McpPublicationFactsV1&Readonly<{command:string;args:readonly string[];cwd:string;environment:Readonly<Record<string,string>>;claims:readonly McpClaimV1[]}>;
export type McpPreparerMessageV1=
 |Readonly<{type:"usable"|"ready";id:number;payload:McpPayloadV1}>
 |Readonly<{type:"progress";line:string}>
 |Readonly<{type:"expected";value:false}>
 |Readonly<{type:"failed";request:"prepare"|"model";status:number;message:string;pluginId?:string}>
 |Readonly<{type:"modelled";pluginId:string}>;
export type McpFrontMessageV1=
 |Readonly<{type:"prepare"|"retire"}>
 |Readonly<{type:"model";pluginId:string;cratePath:string}>
 |Readonly<{type:"held";id:number}>;

/** 📰️ What the front has to watch for a new program, and what it saw there: the published file, never the pinned copy that was admitted (`pinned`, of `digest`). A published file that is no longer those bytes is `stale`, so the front prepares again. `undefined` while there is nothing whole to watch. */
export function mcpHandoverProgramV1(pinned:string|undefined,digest:string|undefined,manifest:string,mode:"prototype"|"release",probe:Readonly<{complete?:(binary:string)=>boolean;fingerprint:(binary:string)=>string}>):Readonly<{watch:string;fingerprint:string}>|undefined{
 const watch=pinned===undefined?undefined:mcpPublishedExecutableV1(pinned,digest,manifest,mode);
 if(watch===undefined||!probe.complete?.(watch))return;
 const seen=probe.fingerprint(watch);
 try{return {watch,fingerprint:createHash("sha256").update(readFileSync(watch)).digest("hex")===digest?seen:"stale"};}catch{return {watch,fingerprint:"stale"};}
}

function read<T>(line:string,definition:object):T|undefined{
 try{const value:unknown=JSON.parse(line);return validateJsonSchemaSubset(definition,value,schema).length?undefined:value as T;}catch{return undefined;}
}
/** 📥️ Admits one line of the preparer; anything else is undefined. */
export const readMcpPreparerMessageV1=(line:string)=>read<McpPreparerMessageV1>(line,schema.definitions.PreparerMessage);
/** 📤️ Admits one line of the front; anything else is undefined. */
export const readMcpFrontMessageV1=(line:string)=>read<McpFrontMessageV1>(line,schema.definitions.FrontMessage);

/** 🙌️ Takes one claim another process of this session holds or held a moment ago. It joins the shared holders directly instead of the arrival queue: a writer waiting there waits for the holder that hands over, so queueing behind it would never end. */
export function claimMcpResourceV1(claim:McpClaimV1,signal:AbortSignal):Promise<ResourceLease>{
 return acquireResourceLease({directory:claim.directory,resource:claim.resource,mode:"shared",signal,timeoutMs:MCP_FRONT_POLICY_V1.claimMilliseconds});
}
