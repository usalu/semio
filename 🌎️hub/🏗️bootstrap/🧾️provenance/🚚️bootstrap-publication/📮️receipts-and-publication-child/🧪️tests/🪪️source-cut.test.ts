import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import Ajv from "ajv";
import schema from "../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🔣️.json" with {type:"json"};
import {trustedBootstrapPublicationReceipt} from "../🟦️.ts";

test("publication receipt authenticates the exact mixed pointer source cut",()=>{
 const profileId="local-stdio-stdio-pdf-open-v1",generationId="1".repeat(64),bundleSha256="2".repeat(64),requestId="3".repeat(32),sourceCutDigest="4".repeat(64),publicationRevision="1";
 const base={profileId,generationId,bundleSha256,publicationRevision};
 const command={schema:"semio.hub.trusted-catalog-publication/v1",profileId,generationId,bundleSha256,requestId,expectedCurrentSha256:null,sourceCutDigest};
 const pointer={...base,sourceCutDigest};
 const digest=createHash("sha256").update(JSON.stringify(pointer)+"\n").digest("hex");
 const receipt={schema:"semio.hub.trusted-catalog-publication-receipt/v1",requestId,profileId,generationId,bundleSha256,publicationRevision,currentSha256:digest,outcome:"durable"};
 const serialize=(value:unknown)=>Buffer.from(JSON.stringify(value)+"\n");
 const ajv=new Ajv({strict:true}),defs=structuredClone(schema);
 delete (defs as Partial<typeof defs>).$ref;
 ajv.addSchema(defs);
 const valid=(id:string)=>ajv.compile({$ref:schema.$id+"#/$defs/"+id});
 expect(valid("TrustedCatalogCurrentPointerV1")(pointer)).toBe(true);
 expect(valid("TrustedCatalogPublicationCommandV1")(command)).toBe(true);
 expect(valid("TrustedCatalogPublicationReceiptV1")(receipt)).toBe(true);
 expect(trustedBootstrapPublicationReceipt(serialize(receipt),command,publicationRevision).currentSha256).toBe(digest);
 expect(()=>trustedBootstrapPublicationReceipt(serialize(receipt),{...command,sourceCutDigest:"5".repeat(64)},publicationRevision)).toThrow("token differs");
 expect(()=>trustedBootstrapPublicationReceipt(serialize(receipt),{...command,sourceCutDigest:null},publicationRevision)).toThrow("source cut is invalid");
 const singletonDigest=createHash("sha256").update(serialize(base)).digest("hex");
 expect(trustedBootstrapPublicationReceipt(serialize({...receipt,currentSha256:singletonDigest}),{profileId,generationId,bundleSha256,requestId},publicationRevision).currentSha256).toBe(singletonDigest);
});
