import {existsSync} from "node:fs";
import {join} from "node:path";
import {pythonEnvironmentInterpreterV1,pythonEnvironmentOfProjectV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🧰️toolchains/🟦️.ts";
import {repositoryCachePartitionRootV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";

/** 🐍️ Checks the exact issued dependency partition for the current locked workspace interpreter. */
export function repositoryPythonEnvironmentMissingV1(workspace:string):boolean{
 if(!existsSync(join(workspace,"pyproject.toml"))||!existsSync(join(workspace,"uv.lock")))return false;
 const roots={dependencies:repositoryCachePartitionRootV1(workspace,"dependencies"),tools:repositoryCachePartitionRootV1(workspace,"tools")};
 try{return !existsSync(pythonEnvironmentInterpreterV1(pythonEnvironmentOfProjectV1(workspace,"workspace",roots)));}catch{return true;}
}
