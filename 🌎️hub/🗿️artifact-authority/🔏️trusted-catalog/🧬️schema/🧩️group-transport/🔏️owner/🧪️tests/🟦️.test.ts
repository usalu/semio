import {expect,test} from "bun:test";
import Ajv from "ajv";
import policy from "../🔣️.json" with {type:"json"};
import corpus from "./🔣️.json" with {type:"json"};
import fixture from "../../🧪️tests/🔣️.json" with {type:"json"};
import {trustedReleaseGroupOwnerBytesV1,trustedReleaseGroupOwnerDigestV1} from "../🟦️.ts";

test("trusted group owner digest agrees with independent neutral vectors",()=>{
 const contract=Object.fromEntries(Object.entries(policy.properties).map(([name,value])=>[name,value.const]));expect(new Ajv({strict:true}).validate(policy,contract)).toBe(true);expect(corpus.vectors.length).toBeGreaterThan(0);
 for(const vector of corpus.vectors){const value=structuredClone(fixture.transport);switch(vector.mutation){case "reorder":value.factories.reverse();break;case "source":value.sourceCutDigest="c".repeat(64);break;case "merged-path":value.descriptor.path="packages/example/merged.semio";break;case "actor":value.factories[0]!.browserActor.sha256="9".repeat(64);break;case "blake3":value.factories[0]!.componentFile.blake3="9".repeat(64);break;case "receipt":value.factories[0]!.receipt.provenanceSha256="9".repeat(64);break;case "app":value.factories[0]!.apps[0]="example#alternate";break;case "unicode-app":value.factories[0]!.apps[0]="exämple#画";break;case "emoji-app":value.factories[0]!.apps[0]="example#📘";break;case "two-apps":value.factories[0]!.apps.push("example#extra");break;case "interfaces":value.factories[0]!.browserActor.importInterfaces.push("wasi:cli/stdout@0.2.0");break;case "codec":value.codecOwner="viewers";break;case "component-size":value.factories[0]!.componentFile.byteLength=value.factories[0]!.receipt.wasmBytes=9;break;case "component-sha":value.factories[0]!.componentFile.sha256=value.factories[0]!.receipt.wasmSha256=value.factories[0]!.browserActor.sourceComponentSha256="9".repeat(64);break;case "descriptor-sha":value.factories[0]!.descriptorFile.sha256=value.factories[0]!.receipt.semanticDescriptorSha256=value.factories[0]!.browserActor.sourceDescriptorByteSha256="9".repeat(64);break;case "actor-policy":value.factories[0]!.browserActor.policySha256="9".repeat(64);break;}
  expect(trustedReleaseGroupOwnerBytesV1(value).length,vector.mutation).toBe(vector.bytes);expect(trustedReleaseGroupOwnerDigestV1(value),vector.mutation).toBe(vector.sha256);
 }
 const broken=structuredClone(fixture.transport);broken.factories[0]!.browserActor.sourceDescriptorByteSha256="0".repeat(64);expect(()=>trustedReleaseGroupOwnerDigestV1(broken)).toThrow();
 const collision=structuredClone(fixture.transport);collision.descriptor.path=collision.factories[0]!.componentFile.path.toUpperCase();expect(()=>trustedReleaseGroupOwnerDigestV1(collision)).toThrow();
 const invalidUnicode=structuredClone(fixture.transport);invalidUnicode.factories[0]!.apps[0]="\ud800";expect(()=>trustedReleaseGroupOwnerDigestV1(invalidUnicode)).toThrow("Well-formed group text required");
});
