import assert from "node:assert/strict";
import { readFile, lstat } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import { preparePersistentPhysicalLockV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";

const root = process.cwd();
const generated = join(import.meta.dirname, "🗑️generated");
const source = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔗️backbone");
const causal = join(root,"🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal");
const stop = new AbortController();
const interrupt = () => stop.abort();
process.once("SIGINT", interrupt);
process.once("SIGTERM", interrupt);

async function missingFlowSourceOwners() {
  const declaration = await readFile(join(source, "🦀️.rs"), "utf8");
  const paths = [...declaration.matchAll(/^#\[path\s*=\s*"(replay-[a-z-]+\.rs)"\]\s*(?:pub\s+)?mod\s+replay(?:_[a-z_]+)?\s*;/gmu)].map(match => match[1]!);
  const atomic = await readFile(join(causal,"🧩️atomic-group.rs"),"utf8");
  const owners = paths.map(path=>({path,directory:source}));
  if (/\bmod\s+prepared_header\s*;/u.test(atomic)) owners.push({path:"prepared-header.rs",directory:causal});
  const missing = await Promise.all(owners.map(async ({path,directory}) => {
    try {
      const file = await lstat(join(directory, path));
      return file.isFile() && file.size > 0 ? undefined : path;
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") return path;
      throw error;
    }
  }));
  const causalCrate = "🧰️framework/🔨️modules/📡️replication/🔗️causal/📦️packages/🦀️rust/🦀️.rs";
  try {
    await readRustSourceClosureV1([causalCrate],root,[],async path=>{
      try { return await readFile(path); }
      catch(error){ if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error; }
    },undefined,undefined,false);
  } catch(error) {
    const refusal=error as {key?:string;values?:{file?:string;module?:string}};
    if(refusal.key!=="process.source.unresolved-module"||!refusal.values?.file||!refusal.values.module)throw error;
    missing.push(refusal.values.file+"#"+refusal.values.module);
  }
  return missing.filter((path): path is string => path !== undefined);
}

try {
  assert(process.argv.length <= 3 && (process.argv[2] === undefined || process.argv[2] === "--check"));
  if (process.argv[2] === "--check") {
    const missing = await missingFlowSourceOwners();
    console.log(JSON.stringify({ready:missing.length === 0, missing}));
  } else {
    const lock = preparePersistentPhysicalLockV1(join(generated, "jack-flow-release-dispatch.l"));
    try {
      assert(lock.tryLock("exclusive"), "The Jack Flow retry already has an owner");
      lock.verify();
      console.log("Waiting for the live replay and causal source owners before retrying Flow.");
      while ((await missingFlowSourceOwners()).length > 0) await delay(20_000, undefined, {signal:stop.signal});
      const env: NodeJS.ProcessEnv = {...process.env, SEMIO_BUILD_MODE:"release"};
      delete env.SEMIO_RUN_ID;
      delete env.SEMIO_RUN_DIRECTORY;
      const command = Bun.spawn(["repo","./📜️script.ts","dev","browser-tools","flow-browser"],{
        cwd:root, env, stdin:"ignore", stdout:"inherit", stderr:"inherit", signal:stop.signal,
      });
      assert.equal(await command.exited,0,"The Flow release owner did not pass");
    } finally { lock.close(); }
  }
} finally {
  process.removeListener("SIGINT",interrupt);
  process.removeListener("SIGTERM",interrupt);
}
