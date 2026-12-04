import {readBuildOwnerRegistryV1} from "../../../../../🚪️admission/🟦️.ts";
import * as producer from "../../../../🟨️.mjs";
import {captureObservedSourceInputsV1,withObservationRoundV1} from "../../../../../../👁️observation/🟨️.mjs";
import {withBuildGraphStagingV1} from "../../../../../../📥️inputs/💾️storage/🟨️.mjs";
import {withScratchDirectoryV1} from "../../../../../../../../../../../🔨️modules/🏃️process/🧹️scratch/🟦️.ts";
import nativeCase from "./🔣️.json" with {type:"json"};

const root=process.cwd();
const registry=readBuildOwnerRegistryV1(JSON.parse(producer.readBuildOwnerRegistrySourceV1(root,"current")));
const owner=registry.owners.find(row=>row.name===nativeCase.owner);
if(!owner)throw Error("Declared native owner required");
await producer.libraryBootstrap;
producer.prepareSourceAnalysesV1();
const targets=[nativeCase.target],selection={kind:"tasks" as const,tasks:[{project:owner.name,target:nativeCase.target}]};
const observed=await withScratchDirectoryV1("owner-oracle",directory=>withBuildGraphStagingV1({root:directory},()=>withObservationRoundV1(()=>captureObservedSourceInputsV1(
 ()=>producer.discoverBuildOwnerAdmissionFactsV1(owner,targets,registry,{workspaceRoot:root,selection,nativeCache:new Map(),nativeClosures:new Map(),preparationControl:{advance:async()=>{}}},[]),undefined,false
))),{root});
await Bun.write(Bun.stdout,JSON.stringify(observed));
