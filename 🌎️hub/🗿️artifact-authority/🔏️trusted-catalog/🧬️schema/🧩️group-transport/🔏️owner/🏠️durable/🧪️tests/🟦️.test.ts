import {expect,test} from "bun:test";
import fixture from "../../../🧪️tests/🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};
import {trustedReleaseGroupDurableOwnerDigestV1} from "../🟦️.ts";

test("durable owner matches independent framing vectors",()=>{
 for(const row of vectors.cases){const group=structuredClone(fixture.transport);switch(row.mutation){case "cut":group.sourceCutDigest="9".repeat(64);break;case "actor":group.factories[0].browserActor.sha256="9".repeat(64);break;case "descriptor":group.descriptor.sha256="9".repeat(64);break;case "codec":group.codecOwner=group.factories[1].component;break;case "order":group.factories.reverse();break;case "app":group.factories[0].apps[0]+="2";break;case "component":group.factories[0].componentFile.sha256="9".repeat(64);group.factories[0].receipt.wasmSha256="9".repeat(64);group.factories[0].browserActor.sourceComponentSha256="9".repeat(64);break;case "size":group.factories[0].componentFile.byteLength++;group.factories[0].receipt.wasmBytes++;break;}expect(trustedReleaseGroupDurableOwnerDigestV1(group),row.mutation).toBe(row.sha256);}
});
