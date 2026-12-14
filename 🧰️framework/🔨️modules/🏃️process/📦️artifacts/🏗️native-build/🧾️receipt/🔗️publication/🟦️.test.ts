import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{readFileSync}from"node:fs";
import Ajv from"ajv";
import{encodeNativePublicationAttestationV1,readNativePublicationAttestationV1}from"./🟦️.ts";
import schema from"./🧬️.schema.json";
import fixture from"./🔣️.json";

test("Native publication attestation binds exactly one compiler output and cut",()=>{const validate=new Ajv({strict:true}).compile(schema),db=new Database(":memory:");try{for(const row of fixture.cases){const value:any={...fixture.good};if(row.mutation==="digest")value.sourceCutSha256="bad";if(row.mutation==="extra")value.extra=true;const name=row.mutation==="name"?"other":fixture.good.executableName,digest=row.mutation==="binary"?"d".repeat(64):fixture.good.executableSha256,shape=validate(value);const expected=Boolean((db.query("select ?1 and ?2=?3 and ?4=?5 ok").get(Number(shape),value.executableName,name,value.executableSha256,digest)as{ok:number}).ok);expect(expected).toBe(row.accepted);const read=()=>readNativePublicationAttestationV1(JSON.stringify(value)+"\n",name,digest);if(expected){expect(read()).toEqual(value);expect(encodeNativePublicationAttestationV1(value)).toBe(JSON.stringify(value)+"\n");}else expect(read).toThrow();}}finally{db.close();}});

test("publication attestation is made only from the actual checked compiler proof",()=>{const owner=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8");expect(owner).toContain("if(options.publicationAttestation)");expect(owner).toContain("requireCheckoutSnapshotRootV1(cargoLiveOriginsV1.get(proof)!.source");expect(owner).toContain("provenanceSha256:receiptSha256");expect(owner).toContain("executableSha256:expected.get");expect(owner).toContain("NATIVE_PUBLICATION_ATTESTATION_FILE_V1");});
