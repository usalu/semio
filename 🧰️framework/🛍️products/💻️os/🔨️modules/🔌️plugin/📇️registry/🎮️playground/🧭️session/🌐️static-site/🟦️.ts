import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {playgroundClosureRootsV1,runtimeComponentClosure} from "../../../../../../../🦑️repo/🔨️modules/📚️library/🕸️dependencies/🧩️runtime/🟨️.mjs";
import schema from "./🔣️.json" with {type:"json"};

type SourceComponent=Readonly<{pluginId:string;dependsOn:readonly string[];consumes:readonly string[];extends?:string;host?:boolean}>;
type Component=SourceComponent & Readonly<{contributes:readonly string[]}>;
export type LocalSiteClosureV1=Readonly<{version:1;variant:string;hubUrl:null;playground:Readonly<{pluginId:string;app?:string;guests?:readonly string[]}>;declared:readonly string[];source:readonly SourceComponent[];verified:readonly Component[]}>;

/** 🧭️ Proves an explicit local site set against fresh component facts and the runtime closure. */
export function resolveLocalSiteClosureV1(value:LocalSiteClosureV1):readonly string[]{
 if(validateJsonSchemaSubset(schema,value).length)throw Error("Closed local site closure required");
 const byId=<T extends SourceComponent>(rows:readonly T[])=>{const out=new Map<string,T>();for(const row of rows){if(out.has(row.pluginId))throw Error("Unique local component identities required");out.set(row.pluginId,row);}return out;};
 const source=byId(value.source),verified=byId(value.verified),declared=new Set(value.declared);
 if(declared.size!==value.declared.length||verified.size!==declared.size||[...verified.keys()].some(id=>!declared.has(id)))throw Error("Exact verified local component set required");
 const same=(a:readonly string[],b:readonly string[])=>JSON.stringify([...a].sort())===JSON.stringify([...b].sort());
 for(const row of verified.values()){const authored=source.get(row.pluginId);if(!authored||!same(authored.dependsOn,row.dependsOn)||!same(authored.consumes,row.consumes)||authored.extends!==row.extends||Boolean(authored.host)!==Boolean(row.host))throw Error("Original component declaration differs");}
 const roots=playgroundClosureRootsV1(value.playground),root=verified.get(value.playground.pluginId);if(root?.host&&!value.playground.app&&!value.playground.guests?.length)throw Error("Unscoped host requires full marketplace");
 for(const row of verified.values())for(const topic of row.consumes){const providers=[...verified.values()].filter(candidate=>candidate.contributes.includes(topic));if(providers.length!==1)throw Error("Exactly one delivered topic provider required: "+topic);}
 const closed=runtimeComponentClosure([...verified.values()],roots);if(closed.length!==declared.size||closed.some(id=>!declared.has(id)))throw Error("Exact complete local runtime closure required");return Object.freeze(closed);
}
