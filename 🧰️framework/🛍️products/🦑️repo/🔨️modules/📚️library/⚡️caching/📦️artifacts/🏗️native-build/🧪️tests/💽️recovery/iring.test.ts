import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";

test("retained descriptor retries are nested inside the exact product lane",()=>{
 const source=readFileSync(join(import.meta.dir,"../../🟦️.ts"),"utf8");
 expect(source).toContain("retainedDescriptorRetryV1(options,purpose)");
 expect(source).toContain("return retryProducedArtifactV1(purpose,()=>purpose===\"produce\"?runContainedArtifactAttemptV1");
 expect(source).toContain("retryRetainedArtifactV1(actual,async child=>");
 expect(source).toContain("recheckRepositoryCompilerStoreLaneV1(store,view,options.invocation,child)");
 expect(source).toContain("requireOwnedPlaygroundSourceCutControlV1(options.invocation,options.descriptorLaneCut,child)");
 expect(source).toContain("compile(view,child)");
});
