/**
 * 🗜️ The compact runtime form of the shared documents the native graph producer reads: the Rust crate embeds this subset instead of the full schemas and policies, so it stays inside the source gate.
 * `bun 🟦️.ts` rewrites 🔣️.json; the test in 🧪️tests/🗜️runtime proves every value equals its full source.
 * @see ../../policy.rs the embedding
 * @see ../../../../../📚️library/🏗️build/🚢️fleet-status/🧬️schema/🗜️runtime/🟦️.ts the precedent
 */
import {readFileSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";

const here=dirname(fileURLToPath(import.meta.url));
const root=join(here,"..","..");
export const GRAPH_RUNTIME_SOURCES_V1={
 roster:join(root,"../🧭️roster/🧬️schema/🔣️.json"),
 caching:join(root,"../../../⚡️caching/🔣️policy.json"),
 workspaces:join(root,"../../../🗂️workspaces/🔣️policy.json"),
 descriptor:join(root,"../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🧬️schema/🔣️.json"),
 retirement:join(root,"../../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧹️retirement/🧬️schema/🔣️.json"),
 generations:join(root,"../🕰️generations/🧬️schema/🔣️.json"),
 custody:join(root,"../🕰️generations/🔐️custody/🧬️schema/🔣️.json"),
 members:join(root,"../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🧬️schema/🔣️.json"),
 writers:join(root,"../../📥️inputs/💾️storage/🧬️schema/🔣️.json"),
 build:join(root,"../../🔣️policy.json"),
 interface:join(root,"../../📥️inputs/🔭️interface/🧬️schema/🔣️.json"),
 taxonomy:join(root,"../../../🔣️taxonomy.json"),
 cache:join(root,"../../🏃️execution/🧬️schema/💾️cache.json"),
} as const;
export const GRAPH_RUNTIME_CONTRACT_KEYS_V1=["ownership","target","previewTarget","checkTarget","nativeConsumers"];
export const GRAPH_RUNTIME_CACHING_KEYS_V1=["generatedDirectories","continuous","uncached","uncachedExact","cachedExact","serialTargets","targetClasses","targetDefaults"];
export const GRAPH_RUNTIME_FILE_V1=join(here,"🔣️.json");
const read=(path:string)=>JSON.parse(readFileSync(path,"utf8"));
const pick=(source:Record<string,any>,keys:string[])=>Object.fromEntries(keys.map(key=>[key,source[key]]));

/** 🗜️ Builds the subset from the full sources. */
export const graphRuntimeSubsetV1=()=>{
 const s=Object.fromEntries(Object.entries(GRAPH_RUNTIME_SOURCES_V1).map(([key,path])=>[key,read(path)])) as Record<keyof typeof GRAPH_RUNTIME_SOURCES_V1,any>;
 return {
  roster:{$defs:{NeverInput:{const:pick(s.roster.$defs.NeverInput.const,["directoryNames","directoryPrefixes"])}}},
  caching:pick(s.caching,GRAPH_RUNTIME_CACHING_KEYS_V1),
  workspaces:{collections:pick(s.workspaces.collections,["names","moduleMember"])},
  descriptor:{definitions:{RelativePreservationProtocol:{const:pick(s.descriptor.definitions.RelativePreservationProtocol.const,["capsulePrefix","capsuleDigestHex"])}}},
  retirement:{definitions:{Policy:{const:pick(s.retirement.definitions.Policy.const,["markerPrefix"])}}},
  generations:{definitions:{Policy:{const:s.generations.definitions.Policy.const}}},
  custody:{definitions:{Policy:{const:pick(s.custody.definitions.Policy.const,["askGraceMilliseconds","directory"])}}},
  members:{definitions:{Protocol:{const:pick(s.members.definitions.Protocol.const,["file","header","maximumAppendBytes"])}}},
  writers:{definitions:{GraphScopeWriterProtocol:{const:pick(s.writers.definitions.GraphScopeWriterProtocol.const,["buckets"])}}},
  build:pick(s.build,["namedInputs"]),
  interface:{definitions:{Policy:{const:s.interface.definitions.Policy.const}}},
  taxonomy:{generatorContracts:Object.fromEntries(Object.entries(s.taxonomy.generatorContracts as Record<string,any>).map(([name,contract])=>[name,pick(contract,GRAPH_RUNTIME_CONTRACT_KEYS_V1.filter(key=>key in contract))]))},
  decisions:Object.fromEntries(Object.values(s.cache.definitions as Record<string,any>).map(row=>[row.properties.class.const,row.properties.reason.enum])),
 };
};
export const graphRuntimeTextV1=()=>`${JSON.stringify(graphRuntimeSubsetV1())}\n`;
if(import.meta.main) writeFileSync(GRAPH_RUNTIME_FILE_V1,graphRuntimeTextV1());
