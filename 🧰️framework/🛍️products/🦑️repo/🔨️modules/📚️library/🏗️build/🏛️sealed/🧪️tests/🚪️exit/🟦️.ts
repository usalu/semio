import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{sealedTextV1}from"../../🟦️.ts";

const boundary=fileURLToPath(new URL("../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🟦️.ts",import.meta.url));
const refusals=["partitionIncomplete","partitionKernelMissing","pinLost","pinAbsent","pinDisagrees"] as const;

test("every refusal of the sealed partition ends its process with a non-zero status after the bilingual internal-error text",()=>{
 for(const key of refusals){
  const message=sealedTextV1(["en"],key,{entry:"kernel/🟦️.ts"}),code=`import{reportBoundaryErrorV1}from${JSON.stringify(boundary)};reportBoundaryErrorV1(new Error(${JSON.stringify(message)}));`;
  const run=spawnSync(process.execPath,["--eval",code],{encoding:"utf8",env:{...process.env,SEMIO_LANGUAGE:"en"}});
  expect(run.stderr,key).toContain("Internal error: [implementation]");expect(run.status,key).toBe(1);
 }
});
