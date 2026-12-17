import type {Readable,Writable} from "node:stream";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {sealedFallbackOfV1,type SealedFallbackV1} from "../../🏛️sealed/🥀️fallback/🟦️.ts";
import {snapshotTextV1} from "../📖️texts/🟦️.ts";

/** 🚫️ The declared rule: the exit code of a stale verdict, the operations that carry it and the shown files and blockers; the schema file is the single source.
 * @see ./🧬️schema/🔣️.json */
export const SNAPSHOT_STALE_RULE_V1=Object.freeze({...schema.definitions.Rule.const});

/** 🚫️ The structured verdict that replaces pass and fail when the files a command used differ between the live tree and the snapshot that ran. */
export type SnapshotStaleV1=Readonly<{version:1;verdict:"stale";command:string;exitCode:number;snapshot:Readonly<{digest:string;used:number}>;changed:Readonly<{count:number;first:readonly string[]}>;implementation?:Readonly<{digest:string;ageSeconds:number;blockers:SealedFallbackV1["rows"]}>}>;

/** ⚖️ The stale verdict of a finished command, or nothing when the verdict may be reported: only a `void` judgement of a declared operation is stale, so a closure that is byte-identical between live tree and snapshot always reports. The implementation fallback, when the tool ran a sealed snapshot because the live tree was blocked, names the blocking files and the age.
 * @see ./🧪️tests/🟦️.ts */
export function snapshotStaleOfV1(input:Readonly<{operation:readonly string[];verdict:Readonly<{kind:"valid"|"void";used:number;changed:readonly string[]}>;digest:string;environment:Readonly<Record<string,string|undefined>>;nowMs:number}>):SnapshotStaleV1|undefined{
 const command=input.operation[0]??"";
 if(input.verdict.kind!=="void"||!SNAPSHOT_STALE_RULE_V1.operations.includes(command))return undefined;
 const fallback=sealedFallbackOfV1(input.environment);
 return Object.freeze({version:1,verdict:"stale",command,exitCode:SNAPSHOT_STALE_RULE_V1.exitCode,snapshot:{digest:input.digest,used:input.verdict.used},changed:{count:input.verdict.changed.length,first:input.verdict.changed.slice(0,SNAPSHOT_STALE_RULE_V1.firstFiles)},...fallback?{implementation:{digest:fallback.digest,ageSeconds:Math.max(0,Math.floor((input.nowMs-fallback.promotedAtMs)/1000)),blockers:fallback.rows.slice(0,SNAPSHOT_STALE_RULE_V1.blockerRows)}}:{}});
}

const age=(seconds:number)=>seconds<3600?Math.floor(seconds/60)+" min":Math.floor(seconds/3600)+" h "+Math.floor(seconds%3600/60)+" min";

/** 🗣️ The lines of a stale verdict in the chosen language: the sentence, and the blocked implementation when there is one; the JSON document is `JSON.stringify(stale)`.
 * @see ./🧪️tests/🔣️.json */
export function snapshotStaleLinesV1(language:"en"|"de",stale:SnapshotStaleV1):readonly string[]{
 const lines=[snapshotTextV1(language,"stale.verdict",{command:stale.command,changed:stale.changed.count,used:stale.snapshot.used,digest:stale.snapshot.digest.slice(0,19),first:stale.changed.first[0]??"-",code:stale.exitCode})];
 if(stale.implementation)lines.push(snapshotTextV1(language,"stale.implementation",{digest:stale.implementation.digest.slice(0,12),age:age(stale.implementation.ageSeconds),rows:stale.implementation.blockers.map(row=>row.path+":"+row.line+":"+row.column+" "+row.message).join("; ")||"-"}));
 return lines;
}

/** 🔎️ Whether the operation carries a stale verdict and so withholds the child's verdict lines until it is judged. */
export const snapshotStaleJudgedV1=(operation:readonly string[]):boolean=>SNAPSHOT_STALE_RULE_V1.operations.includes(operation[0]??"");

/** 🤐️ Forwards a child stream line by line and holds back the lines that state a pass count or a passed file, so a stale run never shows one: the caller prints the held lines only when the verdict stands.
 * @see ./🧪️tests/🟦️.ts */
export function snapshotStaleHoldV1(source:Readable,sink:Writable,held:string[]):void{
 const verdictLine=/^\s*\d+ pass\b|^passed\s|^test-file: .*\bpassed\b/u;let rest="";
 const take=(line:string)=>{if(verdictLine.test(line))held.push(line);else sink.write(line);};
 source.setEncoding("utf8");
 source.on("data",(chunk:string)=>{const parts=(rest+chunk).split(/(?<=\n)/u);rest=parts.at(-1)!.endsWith("\n")?"":parts.pop()!;for(const line of parts)take(line);});
 source.on("end",()=>{if(rest)take(rest);rest="";});
}
