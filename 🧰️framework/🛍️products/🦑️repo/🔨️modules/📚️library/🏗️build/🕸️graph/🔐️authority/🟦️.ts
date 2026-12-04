import type {BuildGraphModuleAuthorityV1} from "../📋️model/🟦️.ts";
import graphSchema from "../🧬️schema/🔣️.json" with{type:"json"};
import graphPinSchemaSource from "../../🧬️schema/📥️pin.json" with{type:"json"};
import type graphSnapshotPolicy from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/🔣️policy.json";
import type exactReadSchema from "../../📥️inputs/🧮️digest/📥️read/🧬️schema/🔣️.json";
import {REVISION_POLICY_V1,captureBoundedSourceRevisionV1,capturePhysicalSourceTextV1,physicalSourceOriginV1,pinnedAuthorityReadV1,type PhysicalSourceModuleMetaV1} from "../../📥️inputs/🔏️revision/🟨️.mjs";
import {fileURLToPath} from "node:url";
import {selectPackageManagerV1} from "../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/📚️catalog/🟦️.ts";
import * as observationV1 from "../../👁️observation/🟨️.mjs";
import {requireCurrentSourceInventoryV1} from "../../📥️inputs/📋️data/📥️load/🟨️.mjs";
import {readBuildOwnerRegistryV1,readBuildOwnerRegistryTextV1} from "../🚪️admission/🟦️.ts";
import {lstatSync} from "node:fs";
import {createHash} from "node:crypto";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import generationSchemaV1 from "../🕰️generations/🧬️schema/🔣️.json" with{type:"json"};
import {declareFormatStampV1} from "../../🧷️format-stamps/🟨️.mjs";
import inferenceProtocolSchemaV1 from "../📥️inference/🔖️stamps/🧬️schema/🔣️.json" with{type:"json"};

export const javascriptManagerV1=selectPackageManagerV1("javascript");

declareFormatStampV1("graph.generation",generationSchemaV1);

/** 🔖️ The declared format stamps whose move makes a loaded graph implementation obsolete: it neither reads nor builds nor publishes a generation any more. */
export const graphFormatStampsV1=Object.freeze(["graph.generation","graph.record","graph.inferrers"]);

/** 📌️ The schema of the pin (path and digest) a caller hands a loader: imported statically, so that it is one of the declared sources of the loader and never an undeclared physical read. */
export const graphPinSchemaV1=graphPinSchemaSource;

/** 📏️ The declared limits of the graph module; its schema file is their single source. */
export const GRAPH_LIMITS_V1=Object.freeze({...graphSchema.definitions.Limits.const});


const graphSnapshotPolicyURLV1=new URL("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/🔣️policy.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),exactReadPolicyURLV1=new URL("../../📥️inputs/🧮️digest/📥️read/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),graphSnapshotPolicyCaptureV1=captureBoundedSourceRevisionV1(fileURLToPath(graphSnapshotPolicyURLV1),REVISION_POLICY_V1.maximumTextBytes,true),exactReadPolicyCaptureV1=captureBoundedSourceRevisionV1(fileURLToPath(exactReadPolicyURLV1),REVISION_POLICY_V1.maximumTextBytes,true);

export const graphSnapshotPolicyV1:typeof graphSnapshotPolicy=Object.freeze(JSON.parse(graphSnapshotPolicyCaptureV1.text??"")),exactSourceReadPolicyV1:typeof exactReadSchema.definitions.Policy.const=Object.freeze(JSON.parse(exactReadPolicyCaptureV1.text??"").definitions.Policy.const);



/** 📖️ Reads each declaration through the same exact source fact boundary as inference. */
export function graphDeclarationV1(path:string):any{const url=new URL("../"+path,physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL));return JSON.parse(pinnedAuthorityReadV1(url.href,()=>{const captured=capturePhysicalSourceTextV1(url,REVISION_POLICY_V1.maximumTextBytes),observed=observationV1.observedFs.readFileSync(url,"utf8");if(observed!==captured)throw Error("Current graph declaration Source changed");return observed;}));}

/** 🧱️ Every file of the graph entry and its split modules: the loaded implementation covers each of them. */
export const graphSelfUrlsV1=():URL[]=>{const origin=physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL);return ["../🟦️.ts","../📥️load/🧭️registry-follow/🟦️.ts",...["🔐️authority","📜️contract","🛑️custody","🕊️release","📁️workspace","🧭️discovery","📍️pin","🏷️retention","🕰️host","🤝️prefetch","📥️load","🎯️resolve"].map(name=>`../${name}/🟦️.ts`)].map(path=>new URL(path,origin));};
/** 🗂️ The graph implementation files whose bytes the module authority covers, and whose loaded bytes every generation names. */
const graphImplementationUrlsV1=():URL[]=>[...graphSelfUrlsV1(),new URL("../../👁️observation/🔢️row-table/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../🧭️roster/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../👁️observation/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../👁️observation/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️inputs/🧮️digest/📥️read/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../👁️observation/📥️reuse/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../👁️observation/📥️reuse/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️inputs/📋️data/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️inputs/📋️data/📥️load/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️inputs/📋️data/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️inputs/🧮️digest/📥️read/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../🚪️admission/🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../🧭️selection/📥️options/🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../🧬️schema/🚪️selection.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../🧬️schema/📋️owners.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../🧬️schema/🚪️admission.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../🧬️schema/🪶️lean.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️inputs/💾️storage/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️inputs/💾️storage/🔒️writer/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️inputs/💾️storage/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️inputs/💾️storage/📒️ledger/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️inputs/🔏️revision/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️inputs/🔏️revision/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../🔁retry/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../🔁retry/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../🗂️generation-files/🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../🕰️generations/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../🕰️generations/🧱️guards/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../🕰️generations/📖️documents/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../🕰️generations/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../🕰️generations/🔌️load/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../🕰️generations/🌍️environment/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../🧭️file-owner/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/👷️closure-read-worker/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️source/🔏️closure/🟢️node/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️source/🔏️closure/🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️source/🔏️closure/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/📡️session/🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/📡️session/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️inputs/🎯️precision/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️inputs/🦀️resolution/🟦️.ts",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️inputs/🦀️resolution/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../📥️inputs/🦀️resolution/💾️receipt/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),new URL("../../🧠️memory/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL)),graphSnapshotPolicyURLV1,new URL("../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/📇️format/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL))];

type GraphSourceFactV1 = Readonly<{sha256:string;size:number;mtimeMs:number}>;

/** 📋 Captures the ordered implementation identity and its published source facts together. */
export function captureGraphImplementationV1(paths:readonly string[],capture:(path:string)=>GraphSourceFactV1){
 const hash=createHash("sha256");
 const rows=paths.map(path=>{
  const fact=Object.freeze(capture(path));
  hash.update(fact.sha256);
  return Object.freeze({kind:"digest" as const,path,fact});
 });
 return Object.freeze({implementation:hash.digest("hex"),rows:Object.freeze(rows)});
}

requireCurrentSourceInventoryV1();
if(typeof observationV1.requireCurrentObservationV1!=="function")throw Error("Loaded observation current-instance guard required");
observationV1.requireCurrentObservationV1();
const loadedImplementationV1=captureGraphImplementationV1(graphImplementationUrlsV1().map(url=>fileURLToPath(url)),path=>{
 const status=lstatSync(path);
 const captured=captureBoundedSourceRevisionV1(path,REVISION_POLICY_V1.maximumSourceBytes);
 return {sha256:captured.sha256,size:captured.byteLength,mtimeMs:status.mtimeMs};
});
export const loadedGraphImplementationRowsV1=loadedImplementationV1.rows;
const publicationUrlV1=new URL("../../🧬️schema/📣️publication.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL));
export const loadedGraphModuleAuthorityV1:BuildGraphModuleAuthorityV1=Object.freeze({
 implementation:loadedImplementationV1.implementation,
 publication:captureBoundedSourceRevisionV1(fileURLToPath(publicationUrlV1),REVISION_POLICY_V1.maximumTextBytes).sha256,
});

/** 🧾️ The modules that define what a remembered owner admission means: the closure of the admission, the roster and the schemas of the admission. The discovery of an owner is named by the declared stamps of the inferrers (`graphAdmissionStampsV1`), not by its bytes: an edit of any other graph module leaves a remembered admission valid, because every remembered row revalidates its own observations.
 * @see ../📥️load/🧠️admission-memo/🟦️.ts */
export const graphAdmissionFormatUrlsV1=():URL[]=>{const origin=physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL);return ["../🚪️admission/🟦️.ts","../🧭️roster/🟨️.mjs","../🧭️file-owner/🟨️.mjs","../../🧬️schema/🚪️admission.json","../../🧬️schema/📋️owners.json","../../🧬️schema/🚪️selection.json"].map(path=>new URL(path,origin));};

/** 🏷️ The declared stamp of every graph inferrer by id, sorted: the protocol versions of the code that derives an owner's facts (discovery, source analyses, script inputs, target policy, ...). A changed result of discovery moves the stamp of its inferrer, so an edit that keeps every stamp (a refactor, an instrument, a comment) keeps every remembered owner fact.
 * @see ../📥️inference/🔖️stamps/🟨️.mjs */
export const graphAdmissionStampsV1=():string[]=>Object.entries(inferenceProtocolSchemaV1.definitions.Protocol.const.inferrers as Record<string,{stamp:string}>).map(([id,row])=>id+"="+row.stamp).sort();

/** 🔖️ The hash of `graphAdmissionFormatUrlsV1` and `graphAdmissionStampsV1`: a remembered admission and the remembered facts of its owners are keyed by it instead of by the whole graph implementation. */
export const graphAdmissionFormatHashV1=(capture:(path:string)=>string=path=>captureBoundedSourceRevisionV1(path,REVISION_POLICY_V1.maximumSourceBytes).sha256,stamps:readonly string[]=graphAdmissionStampsV1()):string=>{const hash=createHash("sha256");for(const url of graphAdmissionFormatUrlsV1())hash.update(capture(fileURLToPath(url)));hash.update(JSON.stringify(stamps));return hash.digest("hex");};

export const loadedGraphAdmissionFormatV1=graphAdmissionFormatHashV1(path=>
 loadedGraphImplementationRowsV1.find(row=>row.path===path)?.fact.sha256
 ?? captureBoundedSourceRevisionV1(path,REVISION_POLICY_V1.maximumSourceBytes).sha256
);
observationV1.registerLoadedImplementationRowsV1(loadedGraphImplementationRowsV1);


/** 🏛️ Reads immutable defining authority of the loaded graph, which is the sealed implementation. */
export function readBuildGraphModuleAuthorityV1():Readonly<BuildGraphModuleAuthorityV1>{return Object.freeze({...loadedGraphModuleAuthorityV1});}


/** 🧷️ Admits only source receipts issued by the exact loaded producer protocol. */
export function buildGraphProducerAuthorityV1(receipt:unknown,module:BuildGraphModuleAuthorityV1):boolean{
 if(validateJsonSchemaSubset(graphDeclarationV1("../🧬️schema/📥️authority.json"),receipt).length)return false;
 const admitted=receipt as {module:BuildGraphModuleAuthorityV1};return admitted.module.implementation===module.implementation&&admitted.module.publication===module.publication;
}


/** 📇️ Refuses caller registry data superseded before the current source boundary. */
export function requireBuildOwnerRegistryAuthorityV1(original:unknown,current:unknown):void{
 if(JSON.stringify(readBuildOwnerRegistryV1(original))!==JSON.stringify(readBuildOwnerRegistryV1(current)))throw Object.assign(Error("Original build owner registry changed before source consumption"),{code:"BUILD_SOURCE_AUTHORITY"});
}


/** 📇 Checks the original registry against the bytes read at the current source boundary. */
export function requireBuildOwnerRegistrySourceV1(original:unknown,source:string):void{
 const current=readBuildOwnerRegistryTextV1(source);
 if(original!==current)requireBuildOwnerRegistryAuthorityV1(original,current);
}
