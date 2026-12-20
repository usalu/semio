import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {chmodSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {pinExecutableArtifact,withPinnedExecutableArtifactV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";
import {captureOwnedCommandResultV1} from "../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🟦️.ts";
import {declareBuildTestEnvelopeV1,withBuildTestInvocationV1} from "../../../../../../../🔨️modules/🏃️process/🧪️testing/📥️invocation/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🎟️capacity/🎫️lease/🟦️.ts";
import {runRetainedRustWorkerTestV1} from "../📸️retained/👷️worker/🎛️run.ts";
import {retainedRustLibtestOutcomeV1} from "../📸️retained/👷️worker/🎛️terminal.ts";

declareBuildTestEnvelopeV1({owner:"test:retained-rust-pinned-harness",maximumElapsedMilliseconds:30_000,capabilities:{}});

test("owned retained harness terminal waits for the child and unchanged pinned artifact",()=>withBuildTestInvocationV1(async invocation=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"retained-pin-")),control=scriptCompilerAdmissionControlV1(invocation,"test:retained-rust-pinned-harness",10_000),file=join(directory,"probe.exe");
 const bytes="tiny fixture",owner="retained-rust-fixture",options={control,leaseDirectory:join(directory,"leases")};
 try{
  writeFileSync(file,bytes,{mode:0o700});
  const artifact=await pinExecutableArtifact(file,join(directory,"pins"),owner,options);
  const stdout="running 1 test\ntest example ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s";
  const run=await withPinnedExecutableArtifactV1(artifact,owner,options,async digest=>{
   const terminal=await captureOwnedCommandResultV1("node",["-e","process.stdout.write(process.argv[1])",stdout],directory,{control,output:{maximumBytes:4096,maximumLines:16}});
   return retainedRustLibtestOutcomeV1(terminal,"example",digest);
  });
  expect(run.executableDigest).toBe(createHash("sha256").update(bytes).digest("hex"));
  expect(run.verdict).toBe("passed");
  let entered=false;
  await expect(withPinnedExecutableArtifactV1(artifact,"wrong-owner",options,async()=>{entered=true;})).rejects.toThrow();
  expect(entered).toBe(false);
  await expect(withPinnedExecutableArtifactV1(artifact,owner,options,async()=>{
   chmodSync(artifact,0o700);
   writeFileSync(artifact,"changed bytes");
   return "discard";
  })).rejects.toThrow();
  await expect(runRetainedRustWorkerTestV1({workspace:directory,invocation,control})).rejects.toThrow("Authenticated retained Rust Worker Original required");
 }finally{rmSync(directory,{recursive:true,force:true});}
}));
