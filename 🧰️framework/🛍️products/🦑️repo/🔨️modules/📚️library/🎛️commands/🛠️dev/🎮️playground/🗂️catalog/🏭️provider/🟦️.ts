import {lstatSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {readBuildOwnerRegistryTextV1} from "../../../../../🏗️build/🕸️graph/🚪️admission/🟦️.ts";
import {loadCatalogBuildProvidersV1} from "../../../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/📣️publication/🏗️build/🟦️.ts";
import {refuseDevV1} from "../../../📖️texts/🟦️.ts";

/** 🔎️ Reads a physical path without following its final symbolic link. */
export function playgroundPhysicalKindV1(path:string):string|null{
 try{const entry=lstatSync(path);return entry.isFile()?"file":entry.isDirectory()?"directory":entry.isSymbolicLink()?"symlink":"other";}
 catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}
}

/** 🎯️ Finds the declared publication roots selected by the configured projection. */
export function matchingCatalogRootIndexesV1(candidates:readonly string[],selected?:string):number[]{
 return candidates.flatMap((candidate,index)=>selected===undefined||candidate===selected?[index]:[]);
}

async function catalogProviderMatchesV1(workspace:string,selected?:string){
 const registry=readBuildOwnerRegistryTextV1(readFileSync(join(workspace,"📋️build-owners.json"),"utf8"));
 const providers=await loadCatalogBuildProvidersV1(registry.catalogProviders.map(({ownerRoot,sourcePath})=>({ownerRoot,sourcePath})),{
  kind:path=>playgroundPhysicalKindV1(join(workspace,path)),
  readText:path=>readFileSync(join(workspace,path),"utf8"),
  load:path=>import(pathToFileURL(resolve(workspace,path)).href),
 });
 const candidates=providers.map(provider=>resolve(workspace,provider.publication.outputRoot));
 const indexes=matchingCatalogRootIndexesV1(candidates,selected===undefined?undefined:resolve(selected));
 return {providers,candidates,indexes};
}

/** 🗂️ Resolves the single configured catalog publication through registered source ports. */
export async function selectPlaygroundCatalogProviderV1(workspace:string,selected?:string){
 const {providers,candidates,indexes}=await catalogProviderMatchesV1(workspace,selected);
 if(indexes.length!==1)throw refuseDevV1("failed","playground.select-one-declared-playground-catalog-publication-throu",{selected:selected??"",candidates:candidates.join(", "),count:String(indexes.length),workspace});
 return providers[indexes[0]!]!;
}

/** 🎯️ Finds a configured catalog publication, or leaves generic staging to its owner. */
export async function findPlaygroundCatalogProviderV1(workspace:string,selected:string){
 const {providers,candidates,indexes}=await catalogProviderMatchesV1(workspace,selected);
 if(indexes.length>1)throw refuseDevV1("failed","playground.select-one-declared-playground-catalog-publication-throu",{selected,candidates:candidates.join(", "),count:String(indexes.length),workspace});
 return indexes.length===0?undefined:providers[indexes[0]!]!;
}
