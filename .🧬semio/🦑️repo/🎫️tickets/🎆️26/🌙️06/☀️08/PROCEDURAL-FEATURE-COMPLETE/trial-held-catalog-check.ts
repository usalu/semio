import assert from "node:assert/strict";
import {resolve} from "node:path";
import {renderSiteCatalog} from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🗂️catalog/📇️render/🟦️.ts";
import {playPaneClosureRoot,playScopeTargets} from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🧩️runtime/🟦️.ts";
import {descriptorAppChannelVersionV1,descriptorContractOfV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🛂️descriptor-verification/⚖️judged-contract/🟦️.ts";
import {requireSiteDescriptorIdentitiesV1} from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🗂️catalog/🔐️descriptors/🟦️.ts";

const root=process.cwd(),contract=descriptorContractOfV1(root,root),roots=playScopeTargets("generation2d,generation3d").map(playPaneClosureRoot),base={workspace:root,judged:root,moduleRoot:resolve(root,"missing-trial-modules"),outputRoot:".",contract,roots,appChannel:descriptorAppChannelVersionV1(contract),heldDescriptors:new Map()};
for(const kind of ["none","all"] as const){const catalog=renderSiteCatalog({...base,partial:{kind,ids:[]}});assert.equal(catalog.sources.length,0);assert(catalog.omitted.length>0);}
assert.throws(()=>renderSiteCatalog(base),/missing/i);
const earlier=new Map([["flow","first"]]);requireSiteDescriptorIdentitiesV1(earlier,new Map([["flow","first"]]));assert.throws(()=>requireSiteDescriptorIdentitiesV1(earlier,new Map([["flow","second"]])));assert.throws(()=>requireSiteDescriptorIdentitiesV1(earlier,new Map()));
console.log("Empty held preview and ordinary missing trial render; strict release still refuses missing descriptors.");
