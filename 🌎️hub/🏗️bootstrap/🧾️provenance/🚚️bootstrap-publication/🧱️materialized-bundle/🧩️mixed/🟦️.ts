import {createHash} from "node:crypto";
import {isDeepStrictEqual} from "node:util";
import {compileJsonSchemaSubset} from "@semio-tech/schema-validator-ts";
import {trustedBootstrapClosureEncoding,trustedBootstrapIdentity,trustedBootstrapTupleOrder,type TrustedBootstrapIdentityV1} from "../../../🧮️bootstrap-claims/🟦️.ts";
import type {TrustedBundleGroupedPackageV1} from "../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-package/🟦️.ts";
import bundleSchema from "../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🔣️.json" with {type:"json"};
import groupSchema from "../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-transport/🔣️.json" with {type:"json"};
import directorySchema from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/🔣️.json" with {type:"json"};
import receiptSchema from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🔣️.json" with {type:"json"};
import {trustedMixedProfileGenerationV1,verifyTrustedMixedProfileGenerationV1} from "../../../../../🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️mixed-bundle/🔏️generation/🟦️.ts";

type OpenTargetV1=TrustedBundleGroupedPackageV1["openTargets"][number];
type VerifiedCatalogRowV1=TrustedBootstrapIdentityV1&Readonly<{openTargets:readonly OpenTargetV1[]}>;
type SelectedOpenTargetV1=Readonly<{package:TrustedBootstrapIdentityV1;target:OpenTargetV1}>;

const contract=compileJsonSchemaSubset(bundleSchema.$defs.TrustedBundleMixedV1,bundleSchema,[groupSchema,directorySchema,receiptSchema]);

/** 🧱️ Assembles a versioned mixed bundle candidate from already verified package and target observations. */
export function assembleTrustedMixedBundleV1(id:string,verifiedPackages:readonly VerifiedCatalogRowV1[],verifiedTargets:readonly SelectedOpenTargetV1[]){
 const packages=structuredClone(verifiedPackages),openTargets=[...structuredClone(verifiedTargets)];
 const selectedClosure=packages.map(({pluginId,packageId,version})=>trustedBootstrapIdentity({pluginId,packageId,version}))
  .sort((left,right)=>trustedBootstrapTupleOrder([left.pluginId,left.packageId,left.version],[right.pluginId,right.packageId,right.version]));
 const byPlugin=new Map(packages.map(record=>[record.pluginId,record] as const));
 if(byPlugin.size!==packages.length)throw Error("Unique selected mixed package required");
 const seen=new Set<string>();
 for(const {package:identity,target} of openTargets){
  const record=byPlugin.get(identity.pluginId),key=JSON.stringify([identity.pluginId,target.surfaceId,target.appId,target.windowKindId,target.role,target.rendererTarget]);
  if(!record||record.packageId!==identity.packageId||record.version!==identity.version||!record.openTargets.some(row=>isDeepStrictEqual(row,target))||seen.has(key))throw Error("Exact uniquely selected mixed catalog target required");
  seen.add(key);
 }
 const selectedClosureSha256=createHash("sha256").update(trustedBootstrapClosureEncoding({selectedClosure})).digest("hex");
 const profile={id,selectedClosure,selectedClosureSha256,openTargets,generationId:""};
 const bundle={schemaVersion:5 as const,profiles:[profile],packages};
 profile.generationId=trustedMixedProfileGenerationV1(bundle,id);
 const violations=contract.validate(bundle);
 if(violations.length)throw Error("Closed mixed trusted catalog required: "+JSON.stringify(violations));
 verifyTrustedMixedProfileGenerationV1(bundle,id);
 return bundle;
}
