import {writeFileSync} from "node:fs";
import {readFleetBazelV1,readFleetCasV1,readFleetGenerationV1,readFleetOffloadV1,readFleetSealedV1,readFleetStorageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🟦️.ts";

const context={root:process.cwd(),environment:process.env,language:"en" as const,now:()=>Date.now()};
const facts:Record<string,unknown>={};
for(const [id,read] of Object.entries({bazel:readFleetBazelV1,storage:readFleetStorageV1,sealed:readFleetSealedV1,generation:readFleetGenerationV1,cas:readFleetCasV1,offload:readFleetOffloadV1})){
 try{Object.assign(facts,await read(context));}catch(error){facts[id+"Error"]=String((error as Error).message).slice(0,300);}
}
writeFileSync(process.argv[2]!,JSON.stringify(facts,null,2)+"\n");
