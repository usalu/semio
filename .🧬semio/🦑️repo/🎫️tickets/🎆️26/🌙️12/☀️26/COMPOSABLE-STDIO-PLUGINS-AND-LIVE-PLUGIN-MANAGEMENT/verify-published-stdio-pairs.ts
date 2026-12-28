import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {verifyStdioPublishedFleet, type StdioPublishedApp, type StdioPublishedOwner, type StdioEditorCatalogue} from "./stdio-published-fleet";
const workspace=new URL("../../../../../../../",import.meta.url);
const {verifySemanticDescriptorPairBytesV1}=await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts",workspace).href);
const {claimOwnedArtifactKinds,descriptorSurfaceArtifactKinds,formatActivationEvent}=await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts",workspace).href);
const {artifactKindActivationOwner}=await import(new URL("🧰️framework/🔨️modules/🎠️kernel/📚️plugin-catalog/🟦️.ts",workspace).href);
const root=fileURLToPath(new URL("🌎️hub/🧩️compositions/🗄️stdio/",workspace));
const source=JSON.parse(await readFile(join(root,"🧩️composition/🔣️.json"),"utf8")) as { owners: { id: string; main: boolean; root: string; tags: string[] }[] };
const fleet: StdioPublishedOwner[]=[];
const editorCatalogue=JSON.parse(await readFile(join(root,"🧪️tests/🧫️fixtures/✏️editor-catalog/🔣️.json"),"utf8")) as StdioEditorCatalogue;
const activation:Array<{pluginId:string;dependsOn:string[];activationEvents:string[]}>=[];
const sort=(values:readonly string[])=>values.slice().sort();
let failures=0;
for(const owner of source.owners){
 const directory=join(root,owner.main?"🧩️component":join(dirname(owner.root),"🧩️component"));
 try{
  const [semantic,packed]=await Promise.all([readFile(join(directory,"🔣️.json")),readFile(join(directory,"🛂️.descriptor.semio"))]);
  const pair=verifySemanticDescriptorPairBytesV1(semantic,packed);
  const descriptor=JSON.parse(semantic.toString("utf8")) as Record<string,unknown> & {
   activationEvents?: unknown[];
   manifest: { tags?: string[]; apps: StdioPublishedApp[]; dependencies?: { pluginId:string }[]; artifactKinds?: unknown[] };
  };
  const manifest=descriptor.manifest;
  assert.equal(pair.pluginId,owner.id);
  assert.equal(pair.packageId,"semio:"+owner.id);
  assert.equal(pair.role,"plugin");
  assert.equal(pair.extends,undefined);
  assert.deepEqual((manifest.dependencies??[]).map(dependency=>dependency.pluginId),owner.main?[]:["stdio"],"runtime prerequisite scope");
  assert.deepEqual(sort(manifest.tags??[]),sort(owner.tags),"tags differ from authored roster");
  const events=(descriptor.activationEvents??[]).map(formatActivationEvent);
  assert(events.every(event=>event?.startsWith("on-artifact-kind:")),"stdio activates on artifact kinds only");
  fleet.push({pluginId:owner.id,apps:manifest.apps,activationKinds:events.map(event=>event!.slice("on-artifact-kind:".length))});
  activation.push({pluginId:owner.id,dependsOn:(manifest.dependencies??[]).map(dependency=>dependency.pluginId),activationEvents:[
   ...(descriptor.activationEvents??[]).map(formatActivationEvent).filter((event):event is string=>event!==undefined),
   ...descriptorSurfaceArtifactKinds(descriptor).map(kind=>"on-artifact-kind:"+kind),
  ]});
  console.log(owner.id+" verified "+pair.semanticSha256+" apps="+manifest.apps.length+" artifactKinds="+(manifest.artifactKinds?.length??0));
 }catch(error){
  failures++;
  console.log(owner.id+" refused "+(error instanceof Error?error.message:error));
 }
}
assert.equal(failures,0,"descriptor pairs missing, stale or invalid");
verifyStdioPublishedFleet(fleet,editorCatalogue);
const catalogue={plugins:claimOwnedArtifactKinds(activation as never),extensions:[]} as never;
for(const [kind,owner] of [["jpg","stdio-image"],["mp4","stdio-video"],["csv","stdio-office"],["docx","stdio-documents"]]){
 assert.equal(artifactKindActivationOwner(catalogue,"s.stdio."+kind),owner);
}
console.log("Canonical descriptor pairs and published activation routing verified");
