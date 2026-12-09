import { refuseBuildV1 } from "../../../../../../📖️texts/🟦️.ts";
import{relative,resolve,sep}from"node:path";
import{fileURLToPath}from"node:url";
import manifest from"../../../../🗂️components/🔣️.json"with{type:"json"};
import protocol from"../../../../🔖️stamps/🧬️schema/🔣️.json"with{type:"json"};
import{readComponentRoster}from"../../../../🪢️revision-graph/🟨️.mjs";
import{implementationAuthorityFilesV1,producerComponentSourceFilesV1}from"../../🟨️.mjs";
import * as coordinates from"../../../../📍️coordinates/📋️paths/🟨️.mjs";
import{CONFORMANCE_CORPUS_V1,conformanceSourceProbesV1}from"../../../../🔖️stamps/🧮️conformance/🟨️.mjs";
import managers from"../../../../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🟨️.cjs";

import policySchema from"../🔣️.json"with{type:"json"};

/** 📋️ Admits the producer roster and conformance corpus through the caller's physical Source port as data only.
 * @param {string} root
 * @param {{exists:(path:string)=>Promise<boolean>;read:(path:string)=>Promise<Uint8Array>}} port */
export async function collectCatalogueDataV1(root,port){
 const library=coordinates.LIBRARY_ROOT,entry=new URL("../../../../🟨️.mjs",import.meta.url);
 const path=(absolute)=>relative(root,absolute).split(sep).join("/");
 const producer=[...producerComponentSourceFilesV1(entry,readComponentRoster(manifest),managers.sourceFilesV1()),...implementationAuthorityFilesV1().map(name=>resolve(library,name))];
 const declared=protocol.definitions.Protocol.const;
 const decoder=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true});
 const required=new Set(producer),policy=policySchema.definitions.Policy.const;
 let probes=0,bytes=0;
 for(const id of declared.derived){
  const provider=CONFORMANCE_CORPUS_V1.providers[id];
  const walk=conformanceSourceProbesV1(provider.entries,library);
  for(let turn=walk.next();;){
   if(turn.done){for(const name of turn.value)required.add(resolve(library,name));break;}
   const name=path(turn.value.path);
   if(++probes>policy.maximumSourceProbes)throw refuseBuildV1("invalid","graph.catalogue-conformance-membership-bound-exceeded");
   if(turn.value.kind==="file"){turn=walk.next(await port.exists(name));continue;}
   const source=await port.read(name);
   bytes+=source.byteLength;
   if(source.byteLength>policy.maximumSourceTextFileBytes||bytes>policy.maximumSourceTextBytes)
    throw refuseBuildV1("invalid","graph.catalogue-conformance-text-bound-exceeded");
   turn=walk.next(decoder.decode(source));
  }
  for(const name of [...provider.schemas,...Object.values(provider.fixtures)])required.add(resolve(library,name));
 }
 required.add(fileURLToPath(new URL("../../../../🔖️stamps/🧬️schema/🔣️.json",import.meta.url)));
 for(const absolute of required)await port.read(path(absolute));
}
