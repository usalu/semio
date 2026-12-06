import {test,expect} from "bun:test";
import {join} from "node:path";
import {admitRepositoryCargoStorageArgumentsV1} from "../../🟦️.ts";
import {withIssuedLawStorageV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧪️tests/🦀️cargo/🟦️.ts";
import {withBuildTestInvocationV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/📥️invocation/🟦️.ts";
import corpus from "./🔣️.json";

test("original compiler storage admits bounded Hub forwarding",async()=>{
 await withBuildTestInvocationV1(original=>withIssuedLawStorageV1(original,new AbortController().signal,async(law,control)=>{
  const context={version:1 as const,compilerConfiguration:join(law.root,"compiler.toml"),buildDirectory:join(law.root,"build"),targetDirectory:join(law.root,"target")};
  for(const row of corpus.cases.filter(row=>row.name.startsWith("hub-final-"))){
   const call=()=>admitRepositoryCargoStorageArgumentsV1(row.args,context,law.storage,control,null);
   if(row.accepted)expect(await call()).toEqual(row.args);else await expect(call()).rejects.toThrow("Cargo compiler forwarding belongs to original repository admission");
  }
 }));
},120000);
