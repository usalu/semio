import {join, dirname} from "node:path";
import {readFileSync, writeFileSync} from "node:fs";
import {snapshotLeaseGuardV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔒️lease/🟦️.ts";
import rules from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔣️.json" with {type:"json"};

const [workspace, command] = process.argv.slice(2);
if (!workspace || !["check", "build"].includes(command ?? "")) throw Error("Frozen workspace and check or build required");
const live = process.cwd();
const module = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts");
const entry = join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts");
const line = "     return withProductLeaseTask(()=>withCompilerStoreDescriptorEmitterV1(repoRoot,options.invocation,store,phase,emitter=>withDescriptorEmitterTaskV1(emitter,options.invocation,async()=>true),undefined,request));";
const replacement = `     const timings=createNativeStorageVerificationTimingsV1();
     const report=()=>console.error("[play-descriptor-storage]",JSON.stringify(timings.stats()));
     const interval=setInterval(report,10000);
     try{
      return await withProductLeaseTask(()=>
       withNativeStorageVerificationObservationV1("mounted-image",timings.observe,()=>withCompilerStoreDescriptorEmitterV1(repoRoot,options.invocation,store,phase,emitter=>withDescriptorEmitterTaskV1(emitter,options.invocation,async()=>true),undefined,request)));
     }finally{clearInterval(interval);report();}`;
const buildPatch = (original: string): string => {
  if (original.split(line).length !== 2) throw Error("Expected exact descriptor handoff source boundary");
  return 'import {createNativeStorageVerificationTimingsV1,withNativeStorageVerificationObservationV1} from "../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/⏱️verification/🟦️.ts";\n' + original.replace(line, replacement);
};
if (command === "check") {
  buildPatch(readFileSync(module, "utf8"));
  console.log("Descriptor handoff diagnostic matches the frozen source");
} else {
  if (process.platform !== "darwin") throw Error("Mounted Darwin Products diagnostic required");
  const environment = {
    ...process.env,
    SEMIO_WORKSPACE_ROOT: workspace,
    REPO_ROOT: workspace,
    SEMIO_MACHINE_STATE_DIRECTORY: join(live, ".cache"),
    SEMIO_SOURCE_SNAPSHOT_MODE: "off",
    SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT: live,
    SEMIO_OFFLOAD: "never",
    SEMIO_REPO_PROFILE: "json",
  };
  await snapshotLeaseGuardV1(dirname(workspace), "p", rules.storage.lockSuffix, async () => {
    const original = readFileSync(module, "utf8");
    const patched = buildPatch(original);
    writeFileSync(module, patched);
    try {
      const child = Bun.spawn([process.execPath, entry, "repo", "--tool=semio", "run", "@semio-tech/semio-tech-play:build", "--configuration=release", "--exclude-dependencies", "--lang=en"], {
        cwd: workspace, env: environment, stdin: "inherit", stdout: "inherit", stderr: "inherit",
      });
      const interrupt = () => child.kill("SIGINT");
      const terminate = () => child.kill("SIGTERM");
      process.once("SIGINT", interrupt);
      process.once("SIGTERM", terminate);
      try { process.exitCode = await child.exited; }
      finally {
        process.removeListener("SIGINT", interrupt);
        process.removeListener("SIGTERM", terminate);
      }
    } finally {
      if (readFileSync(module, "utf8") === patched) writeFileSync(module, original);
    }
  });
}
