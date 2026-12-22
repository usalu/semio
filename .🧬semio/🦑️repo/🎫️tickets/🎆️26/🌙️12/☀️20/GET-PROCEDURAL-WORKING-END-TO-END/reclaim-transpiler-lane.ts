#!/usr/bin/env repo
import {createHash} from "node:crypto";
import {createReadStream,realpathSync,statfsSync} from "node:fs";
import {dirname,join,relative,resolve,sep} from "node:path";
import {fileURLToPath} from "node:url";
import {Script,ScriptRouter,scriptInvocationEnvironment} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {runRepoScriptMain} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏃️process/🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts";
import {withRepositoryCompilerStoreV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts";
import {removeIdleLaneV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts";
import {readLaneV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import {compilerActiveInLaneV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🛡️compilers/🟦️.ts";

const lanes = {
 "q175a17": {crateKey:"a35d6a24fe3b", usedMs:1797812448332, crate:"semio-native-transpile"},
 "p3c2cf2": {crateKey:"6eea42dc8157", usedMs:1797814944806, crate:"semio-hub-procedural"},
 "p9fda24": {crateKey:"6cfaad2b6ef6", usedMs:1797818226569, crate:"semio-hub-procedural-component"},
} as const;
const transpilerSha256 = "5218290401bbb670bd34cdd447e187941a7782e65077e6526cd1afbe6a530663";

class ReclaimClosedCompilerLane extends Script {
 async run(args:string[]):Promise<void> {
  const [expectedImage, lane] = args;
  if (args.length !== 2 || !expectedImage || resolve(expectedImage) !== expectedImage || process.platform !== "darwin" || !lane || !Object.hasOwn(lanes, lane)) throw Error("An exact closed lane and absolute managed compiler mount on Darwin are required");
  const expected = lanes[lane as keyof typeof lanes];
  if (lane === "q175a17") {
   const executable = join(this.repoRoot, ".cache/b/p/m/browser/prototype/tools/native-transpile/darwin/semio-native-transpile");
   const hash = createHash("sha256");
   for await (const chunk of createReadStream(executable)) hash.update(chunk);
   if (hash.digest("hex") !== transpilerSha256) throw Error("The published transpiler does not match the recorded product");
  }
  const control = scriptCompilerAdmissionControlV1(this.invocation, "retire-closed-compiler-lane", 0);
  const environment = scriptInvocationEnvironment(this.invocation, process.env);
  await withRepositoryCompilerStoreV1(this.repoRoot, "prototype", control, environment, async (store, actual) => {
   const cache = store.environment.SEMIO_UNIT_CACHE_ROOT;
   if (!cache || realpathSync(store.root) !== expectedImage || realpathSync(cache) !== join(expectedImage, "u")) throw Error("The compiler owner selected a different image");
   await store.storage.recheck();
   const record = readLaneV1(cache, lane);
   if (record?.crateKey !== expected.crateKey || record.usedMs !== expected.usedMs || record.crates?.length !== 1 || record.crates[0] !== expected.crate || compilerActiveInLaneV1(store.root, lane)) throw Error("The recorded closed compiler lane is unavailable");
   const before = statfsSync(store.root);
   actual.signal.throwIfAborted();
   const removed = removeIdleLaneV1(cache, lane, Date.now());
   if (!removed) throw Error("The lane owner declined retirement");
   await store.storage.recheck();
   const after = statfsSync(store.root);
   console.log(JSON.stringify({lane, beforeMiB:before.bavail * before.bsize / 1048576, afterMiB:after.bavail * after.bsize / 1048576}));
  });
 }
}

const router = new ScriptRouter(dirname(fileURLToPath(import.meta.url))).register("reclaim", ReclaimClosedCompilerLane);
await runRepoScriptMain(router, import.meta.url, {freshCapabilities: argv => createNativeBuildCallerCapabilitiesV1(router.repoRoot, ["./" + relative(router.repoRoot, import.meta.path).split(sep).join("/"), ...argv], "semio", process.env)});
