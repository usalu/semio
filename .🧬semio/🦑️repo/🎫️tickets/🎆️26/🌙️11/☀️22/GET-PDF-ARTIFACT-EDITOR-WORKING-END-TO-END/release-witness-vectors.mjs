import {createHash} from "node:crypto";
import {mkdir} from "node:fs/promises";

const root=process.cwd(),catalog=`${root}/🌎️hub/🗿️artifact-authority/🔏️trusted-catalog`,dir=`${catalog}/🧬️schema/🧩️release-witness/🧪️tests`;
const input=await Bun.file(`${catalog}/🧾️descriptor/💾️retained-assets/🧩️grouped-module/🧪️tests/🔣️.json`).json();
const {trustedReleaseGroupOwnerDigestV1}=await import(`${catalog}/🧬️schema/🧩️group-transport/🔏️owner/🟦️.ts`);
const {trustedReleaseGroupDurableOwnerDigestV1}=await import(`${catalog}/🧬️schema/🧩️group-transport/🔏️owner/🏠️durable/🟦️.ts`);
const roster=structuredClone(input.roster);for(const member of roster.members)delete member.compiler.originalArtifact.path;
const witness={version:1,groupOwnerSha256:trustedReleaseGroupDurableOwnerDigestV1(input.transport),groupEvidenceSha256:trustedReleaseGroupOwnerDigestV1(input.transport),roster,transport:input.transport,module:{defaultComponent:input.manifest.defaultComponent,factories:input.manifest.factories,files:input.manifest.files},moduleRecord:input.record};
const bytes=Buffer.from(`${JSON.stringify(witness)}\n`),releaseWitness={path:"packages/example/witness.json",byteLength:bytes.length,sha256:createHash("sha256").update(bytes).digest("hex")},index={version:1,generationId:"1".repeat(64),sourceCutDigest:roster.sourceCutDigest,groups:[{pluginId:roster.pluginId,packageId:roster.packageId,releaseWitness}]};
await mkdir(dir,{recursive:true});await Bun.write(`${dir}/🔣️.json`,`${JSON.stringify({witness,utf8:bytes.toString("utf8"),releaseWitness,index,cases:["exact","bytes","cut","component","actor","compiler","module","path","owner","evidence","extra"]},null,2)}\n`);
