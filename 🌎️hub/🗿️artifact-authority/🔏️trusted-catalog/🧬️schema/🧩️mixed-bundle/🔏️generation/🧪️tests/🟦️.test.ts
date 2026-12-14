import {test,expect} from "bun:test";
import fixture from "../../🧪️tests/🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};
import {trustedMixedProfileGenerationV1,verifyTrustedMixedProfileGenerationV1} from "../🟦️.ts";

test("mixed generation matches independent vectors",()=>{
 for(const row of vectors.cases){const b=structuredClone(fixture.bundle),[group,single]=b.packages;switch(row.mutation){case "group-owner":group.groupOwnerSha256="9".repeat(64);break;case "group-evidence":group.groupEvidenceSha256="9".repeat(64);break;case "group-module":group.pluginModule.sha256="9".repeat(64);break;case "group-cut":group.group.sourceCutDigest="9".repeat(64);break;case "singleton-component":single.component.sha256="9".repeat(64);break;case "singleton-actor":single.browserActor.sha256="9".repeat(64);break;case "protocol":group.executionProtocol.appChannelVersion++;break;case "codec":group.nativeCodecs.push({artifactKind:"example",artifactSchema:"example@1",packSchemaHash:"9".repeat(64)});break;case "target":b.profiles[0].openTargets[0].target.appId+="-alternate";break;case "unicode":group.pluginModule.path="packages/é📘/module.json";break;case "escape":group.pluginModule.path="packages/quote\"slash\\line\n";break;}expect(trustedMixedProfileGenerationV1(b,"fixture"),row.mutation).toBe(row.sha256);}
});

test("mixed generation must be verified before admission",()=>{const bundle=structuredClone(fixture.bundle);expect(()=>verifyTrustedMixedProfileGenerationV1(bundle,"fixture")).toThrow();bundle.profiles[0].generationId=trustedMixedProfileGenerationV1(bundle,"fixture");expect(()=>verifyTrustedMixedProfileGenerationV1(bundle,"fixture")).not.toThrow();bundle.packages[0].pluginModule.sha256="8".repeat(64);expect(()=>verifyTrustedMixedProfileGenerationV1(bundle,"fixture")).toThrow();});
