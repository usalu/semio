import type {BuildGraphModuleAuthorityV1} from "../📋️model/🟦️.ts";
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
import graphSchema from "../🧬️schema/🔣️.json" with{type:"json"};
import generationSchemaV1 from "../🕰️generations/🧬️schema/🔣️.json" with{type:"json"};
import {declareFormatStampV1} from "../../🧷️format-stamps/🟨️.mjs";
import observationSchemaV1 from "../../👁️observation/🧬️schema/🔣️.json" with{type:"json"};
import inferenceProtocolSchemaV1 from "../📥️inference/🔖️stamps/🧬️schema/🔣️.json" with{type:"json"};

export const javascriptManagerV1=selectPackageManagerV1("javascript");

declareFormatStampV1("graph.generation",generationSchemaV1);

/** 🔖️ The declared format stamps whose move makes a loaded graph implementation obsolete: it neither reads nor builds nor publishes a generation any more. */
export const graphFormatStampsV1=Object.freeze(["graph.generation","graph.record","graph.inferrers"]);

import materials from "./📋️sources/🔣️.json" with{type:"json"};
export {graphPinSchemaV1,GRAPH_LIMITS_V1,graphSnapshotPolicyV1} from "../📏️policy/🟦️.ts";

const exactReadPolicyURLV1=new URL("../../📥️inputs/🧮️digest/📥️read/🧬️schema/🔣️.json",physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL));
export const exactSourceReadPolicyV1:typeof exactReadSchema.definitions.Policy.const=Object.freeze(JSON.parse(captureBoundedSourceRevisionV1(fileURLToPath(exactReadPolicyURLV1),REVISION_POLICY_V1.maximumTextBytes,true).text??"").definitions.Policy.const);

/** 📖️ Reads each declaration through the same exact source fact boundary as inference. */
export function graphDeclarationV1(path:string):any{const url=new URL("../"+path,physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL));return JSON.parse(pinnedAuthorityReadV1(url.href,()=>{const captured=capturePhysicalSourceTextV1(url,REVISION_POLICY_V1.maximumTextBytes),observed=observationV1.observedFs.readFileSync(url,"utf8");if(observed!==captured)throw Error("Current graph declaration Source changed");return observed;}));}

/** 🧱️ Every file of the graph entry and its split modules: the loaded implementation covers each of them. */
export const graphSelfUrlsV1=():URL[]=>materials.graphSelf.map(graphMaterialUrlV1);
const graphMaterialUrlV1=(path:string)=>new URL("../../../"+path,physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL));
/** 🗂️ The graph implementation files whose bytes the module authority covers, and whose loaded bytes every generation names. */
const graphImplementationUrlsV1=():URL[]=>[...graphSelfUrlsV1(),...materials.graphAdditional.map(graphMaterialUrlV1)];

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
const loadedPublicationV1=captureBoundedSourceRevisionV1(fileURLToPath(publicationUrlV1),REVISION_POLICY_V1.maximumTextBytes).sha256;

/** 🔢️ The version of what a remembered admission means in code: raised by hand when the admission, roster or file-owner modules change what an owner admission is, never by an edit that leaves its meaning (a CLI selection, a refactor, an instrument). It is a stamp of the format hash, beside the schemas.
 * @see ../📥️load/🧠️admission-memo/🟦️.ts */
export const GRAPH_ADMISSION_FORMAT_VERSION_V1=1;

/** 🧾️ The content that defines what a remembered owner admission means: the schemas of the admission and the explicit format version `GRAPH_ADMISSION_FORMAT_VERSION_V1` (a stamp of the format hash). The discovery of an owner is named by the declared stamps of the inferrers (`graphAdmissionStampsV1`), not by its bytes: an edit of any other graph module leaves a remembered admission valid, because every remembered row revalidates its own observations.
 * @see ../📥️load/🧠️admission-memo/🟦️.ts */
export const graphAdmissionFormatUrlsV1=():URL[]=>{const origin=physicalSourceOriginV1(import.meta.url,(import.meta as PhysicalSourceModuleMetaV1).semioPhysicalSourceURL);return ["../../🧬️schema/🚪️admission.json","../../🧬️schema/📋️owners.json","../../🧬️schema/🚪️selection.json"].map(path=>new URL(path,origin));};

/** 🏷️ The declared stamp of every graph inferrer by id, sorted: the protocol versions of the code that derives an owner's facts (discovery, source analyses, script inputs, target policy, ...). A changed result of discovery moves the stamp of its inferrer, so an edit that keeps every stamp (a refactor, an instrument, a comment) keeps every remembered owner fact.
 * @see ../📥️inference/🔖️stamps/🟨️.mjs */
export const graphAdmissionStampsV1=():string[]=>[...Object.entries(inferenceProtocolSchemaV1.definitions.Protocol.const.inferrers as Record<string,{stamp:string}>).map(([id,row])=>id+"="+row.stamp),"admission-format-version="+GRAPH_ADMISSION_FORMAT_VERSION_V1].sort();

/** 🔖️ The hash of `graphAdmissionFormatUrlsV1` and `graphAdmissionStampsV1`: a remembered admission and the remembered facts of its owners are keyed by it instead of by the whole graph implementation. */
export const graphAdmissionFormatHashV1=(capture:(path:string)=>string=path=>captureBoundedSourceRevisionV1(path,REVISION_POLICY_V1.maximumSourceBytes).sha256,stamps:readonly string[]=graphAdmissionStampsV1()):string=>{const hash=createHash("sha256");for(const url of graphAdmissionFormatUrlsV1())hash.update(capture(fileURLToPath(url)));hash.update(JSON.stringify(stamps));return hash.digest("hex");};

export const loadedGraphAdmissionFormatV1=graphAdmissionFormatHashV1(path=>
 loadedGraphImplementationRowsV1.find(row=>row.path===path)?.fact.sha256
 ?? captureBoundedSourceRevisionV1(path,REVISION_POLICY_V1.maximumSourceBytes).sha256
);
observationV1.registerLoadedImplementationRowsV1(loadedGraphImplementationRowsV1);

const canonicalStampJsonV1=(value:unknown):string=>Array.isArray(value)?"["+value.map(canonicalStampJsonV1).join(",")+"]":value!==null&&typeof value==="object"?"{"+Object.keys(value).sort().map(key=>JSON.stringify(key)+":"+canonicalStampJsonV1((value as Record<string,unknown>)[key])).join(",")+"}":JSON.stringify(value);

/** 🪪️ The producer a published graph receipt names: the format hash of the admission (the modules that define what an admission means and the declared stamp of every inferrer), the stamp of the generation format and the stamp of the persisted project record, never the bytes of the other graph modules. An edit that keeps every declared stamp (a refactor, an instrument, a promotion of the sealed implementation) keeps every receipt, because each receipt revalidates the source observations it was derived from; a move of a stamp is the declared way to retire them.
 * @see ../📥️load/🟦️.ts
 * @see ./🧪️tests/🪪️producer-stamp/🟦️.ts */
export function graphProducerStampV1(parts:Readonly<{admission:string;generation:unknown;record:unknown}>):string{
 return createHash("sha256").update(canonicalStampJsonV1([parts.admission,parts.generation,parts.record])).digest("hex");
}
export const loadedGraphProducerStampV1=graphProducerStampV1({admission:loadedGraphAdmissionFormatV1,generation:generationSchemaV1.definitions.Identity.const,record:observationSchemaV1.$defs.record.const.stamp});
export const loadedGraphModuleAuthorityV1:BuildGraphModuleAuthorityV1=Object.freeze({implementation:loadedGraphProducerStampV1,publication:loadedPublicationV1});


/** 🏛️ Reads the immutable defining authority of the loaded graph: the producer stamp and the publication schema. */
export function readBuildGraphModuleAuthorityV1():Readonly<BuildGraphModuleAuthorityV1>{return Object.freeze({...loadedGraphModuleAuthorityV1});}


/** 🧷️ Admits only source receipts issued by the exact loaded producer protocol. */
export function buildGraphProducerAuthorityV1(receipt:unknown,module:BuildGraphModuleAuthorityV1):boolean{
 if(validateJsonSchemaSubset(graphDeclarationV1("../🧬️schema/📥️authority.json"),receipt).length)return false;
 const admitted=receipt as {module:BuildGraphModuleAuthorityV1};return admitted.module.implementation===module.implementation&&admitted.module.publication===module.publication;
}


/** 🧱️ The typed refusal of a read whose admitted owner registry is not the registry at the source boundary, in English and German; its text is declared by the graph schema.
 * @see ../🧬️schema/🔣️.json */
export function ownerRegistryChangedV1():Error{
 const text=graphSchema.definitions.OwnerRegistryChanged.const;
 return Object.assign(Error(text.en+" | "+text.de),{code:text.code});
}


/** 📇️ Refuses caller registry data superseded before the current source boundary. */
export function requireBuildOwnerRegistryAuthorityV1(original:unknown,current:unknown):void{
 if(JSON.stringify(readBuildOwnerRegistryV1(original))!==JSON.stringify(readBuildOwnerRegistryV1(current)))throw ownerRegistryChangedV1();
}


/** 📇 Checks the original registry against the bytes read at the current source boundary. */
export function requireBuildOwnerRegistrySourceV1(original:unknown,source:string):void{
 const current=readBuildOwnerRegistryTextV1(source);
 if(original!==current)requireBuildOwnerRegistryAuthorityV1(original,current);
}
