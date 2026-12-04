import { createHash } from "node:crypto";
import { lstat } from "node:fs/promises";
import { join } from "node:path";
import { BundleScript } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "@semio-tech/process/compiler-capacity";
import { withRepositoryCacheStoreV1 } from "@semio-tech/repo-lib/storage";
import { artifactsStorageSchema, readNativeCallerAuthorityV1, withRepositoryArtifactGroupV1, withRepositoryArtifactGroupTaskV1 } from "@semio-tech/repo-lib/artifacts";
import { runtimeCatalogBuildInventoryV1 } from "@semio-tech/plugin-registry/catalog-view";
import { componentModuleOwnerV1 } from "@semio-tech/plugin-registry/deployment";
import { builtPluginModulesRootIn } from "@semio-tech/framework-os-dev/activation";
import { assertComponentCheckoutProvenanceV1 } from "../📦️model/📸️provenance/🟦️.ts";
import { COMPONENT_SOURCES_FILE, parseComponentSourcesV1 } from "../🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { withComponentModelV1 } from "../📦️model/👓️reading/🟦️.ts";
import { encodeComponentReceiptV1 } from "../🖨️describe/🏷️component-receipt/🟦️.ts";
import { fileDigest, readArtifactBytesV1 } from "../🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { admitPublishedReferenceV1, verifyReferencePairV1, type CoreV1 } from "./📋️contract/🟦️.ts";

/** 🔐️ Reads one selected model and browser module concurrently under their issued publication leases. */
export class PluginReferenceScript extends BundleScript {
  async run(args:string[]):Promise<void> {
    if(args.length!==1||!args[0])throw Error("Plugin reference requires exactly one plugin ID");
    const mode=readNativeCallerAuthorityV1(this.invocation.capabilities).original.buildMode, phase=scriptCompilerAdmissionControlV1(this.invocation,"browser:reference",0), catalog=runtimeCatalogBuildInventoryV1(), matches=[...catalog.plugins,...catalog.extensions].filter(row=>row.pluginId===args[0]&&row.directoryName!==undefined);
    if(matches.length!==1)throw Error("Exactly one deployed catalog plugin required");
    const row=matches[0]!, path=join(builtPluginModulesRootIn(this.repoRoot,mode),row.directoryName!), policy=artifactsStorageSchema.definitions.Protocol.const;
    const result=await withComponentModelV1(this.repoRoot,this.invocation,{version:1,mode,pluginId:row.pluginId,cratePath:row.cratePath},phase,model=>withRepositoryCacheStoreV1(this.repoRoot,"products",this.invocation,model.control,(store,storePhase)=>withRepositoryArtifactGroupV1({workspace:this.repoRoot,invocation:this.invocation,storage:store.storage,control:store.control,phaseControl:storePhase,requests:[{version:1,path,owner:componentModuleOwnerV1(row.cratePath),maximumBytes:policy.maximumOutputBytes,maximumFiles:policy.maximumFiles}]},group=>withRepositoryArtifactGroupTaskV1(group,this.invocation,async artifacts=>{
      const module=artifacts.artifacts.find(item=>item.path===path);
      if(!module)throw Error("Exact retained browser module required");
      const encoded=await readArtifactBytesV1(join(path,"🧾️transpile.json"),policy.maximumManifestBytes,module.control.signal), receipt:unknown=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(encoded)), componentReceiptSha256=createHash("sha256").update(encodeComponentReceiptV1(model.receipt)).digest("hex");
      const cores:CoreV1[]=[];
      for(const name of module.files.filter(name=>/\.core[^/]*\.wasm$/u.test(name)).sort()){
        const file=join(path,name), bytes=(await lstat(file)).size, sha256=await fileDigest(file,module.control.signal);
        cores.push({path:name,bytes,sha256});
      }
      verifyReferencePairV1(receipt,mode,componentReceiptSha256,model.receipt.wasmSha256,cores);
      const sourceBytes=await readArtifactBytesV1(join(path,COMPONENT_SOURCES_FILE),policy.maximumOutputBytes,module.control.signal),sources=parseComponentSourcesV1(new TextDecoder("utf-8",{fatal:true}).decode(sourceBytes));
      if(sources.sourceTreeDigest!==model.receipt.sourceTreeDigest)throw Error("Model and browser source receipts differ");
      await assertComponentCheckoutProvenanceV1(this.repoRoot,{sourceTreeDigest:sources.sourceTreeDigest,sources:sources.rows},module.control.signal,"live");
      const reference=admitPublishedReferenceV1({version:1,identity:"published",pluginId:row.pluginId,mode,componentReceiptSha256,rawComponentSha256:model.receipt.wasmSha256,cores});
      await artifacts.recheck(); await model.recheck();
      return reference;
    }))));
    console.log(JSON.stringify(result));
  }
}
