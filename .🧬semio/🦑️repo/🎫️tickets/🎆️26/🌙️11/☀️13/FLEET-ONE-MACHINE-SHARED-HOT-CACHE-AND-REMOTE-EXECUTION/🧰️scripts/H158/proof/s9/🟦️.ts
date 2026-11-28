import {createHash} from "node:crypto";
import {relative} from "node:path";
import {createIssuedResourceControlV1} from "../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {withRepositoryBuildInferenceDatasetV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🟨️.mjs";
import {privateGraphWorkspaceV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧪️tests/🕸️graph/🧰️support/🟦️.ts";

/** 🪪️ Runs `body` with a source directory inside the private graph repository of this test process, beneath a genuine Original inference dataset of its own (identity from `name`): source facts then resolve their cache under that dataset's graph writer custody and the dataset is retired afterwards, so no law writes into the checkout or a path of its own choosing. @see ../../../../🏗️build/📥️inputs/💾️storage/🟨️.mjs */
export async function withImportEdgeDatasetV1<T>(name:string,body:(source:string)=>Promise<T>):Promise<T>{
 const workspace=await privateGraphWorkspaceV1(),source=await workspace.scratch("ie-"),identity=createHash("sha256").update(name+source).digest("hex");
 return workspace.invoke(original=>withRepositoryBuildInferenceDatasetV1(workspace.root,original,createIssuedResourceControlV1(original,"graph:import-edges",0),{version:1,identity,sourceRoot:relative(workspace.root,source).replaceAll("\\","/")},async(dataset:{retire():Promise<void>})=>{try{return await body(source);}finally{await dataset.retire();}}),{owner:"import-edges-source-facts",maximumElapsedMilliseconds:120000});
}
