import {expect,test} from "bun:test";
import fixture from "../../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️mixed-bundle/🧪️tests/🔣️.json" with {type:"json"};
import vectors from "../../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️mixed-bundle/🔏️generation/🧪️tests/🔣️.json" with {type:"json"};
import {assembleTrustedMixedBundleV1} from "../🟦️.ts";

test("mixed catalog composition seals exact selected packages and targets under the independent generation witness",()=>{
 const profile=fixture.bundle.profiles[0]!,packages=fixture.bundle.packages;
 const bundle=assembleTrustedMixedBundleV1(profile.id,packages as never,profile.openTargets as never);
 expect(bundle.profiles[0]!.selectedClosure).toEqual(profile.selectedClosure);
 expect(bundle.profiles[0]!.selectedClosureSha256).toBe(profile.selectedClosureSha256);
 expect(bundle.profiles[0]!.generationId).toBe(vectors.cases.find(row=>row.mutation==="none")!.sha256);
 expect(bundle.packages).toEqual(packages);
 const changed=structuredClone(profile.openTargets);changed[0]!.target.windowKindId="other-window";
 expect(()=>assembleTrustedMixedBundleV1(profile.id,packages as never,changed as never)).toThrow("selected mixed catalog target");
 expect(()=>assembleTrustedMixedBundleV1(profile.id,packages as never,[...profile.openTargets,...profile.openTargets] as never)).toThrow("selected mixed catalog target");
 expect(()=>assembleTrustedMixedBundleV1(profile.id,[...packages,...packages] as never,[])).toThrow("Unique selected mixed package");
});
