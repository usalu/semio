import { existsSync, readFileSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { strict as assert } from "node:assert";

const [root, action] = process.argv.slice(2);
const load = (name:string) => import(pathToFileURL(join(root,name)).href);
const authority = await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const modules = "🧰️framework/🛍️products/🦑️repo/🔨️modules/";
const mcp = modules + "💻️client/🔌️mcp/";
await authority.receiveOrOpenScriptProcessInvocationV1(process.env,"repository:build",async invocation => {
  if (action === "test") {
    const execution = await load(modules + "📚️library/📦️packages/🟦️typescript/🧪️testing/🎛️repository-command/🟦️.ts");
    const test = (base:string) => "./" + base + "/🧪️tests/🟦️.ts";
    await execution.runRepositoryTestCommand(process.execPath,["test",test(mcp + "📥️installation"),test(modules + "📚️library/🔍️discovery/🐹️go-layout")],{cwd:root,env:authority.scriptInvocationEnvironment(invocation,process.env)});
    return;
  }
  const installer = await load(mcp + "📥️installation/🟦️.ts");
  const receipt = join(homedir(),".local/share/semio/repo/current.json");
  const publicFile = join(homedir(),".local/bin/repo");
  const verify = await load(mcp + "📥️installation/✅️verification/🟨️.mjs");
  const install = () => installer.installNativeRepoV1({root:join(root,mcp),repoRoot:root,invocation});
  if (action === "single") assert.equal(verify.verifiedNativeRepoV1({}),"");
  if (action === "upgrade") assert.equal(verify.verifiedNativeRepoV1({}),publicFile);
  await install();
  const selected = readFileSync(receipt,"utf8"), inode = statSync(publicFile).ino;
  const generation = JSON.parse(selected).generation;
  const directory = join(homedir(),".local/share/semio/repo/g",generation);
  assert.equal(JSON.parse(readFileSync(join(directory,"pair.json"),"utf8")).backend,null);
  assert(!existsSync(join(directory,"repo-build")));
  assert.equal(verify.verifiedNativeRepoV1({}),publicFile);
  await install();
  assert.equal(readFileSync(receipt,"utf8"),selected);
  assert.equal(statSync(publicFile).ino,inode);
  assert.equal(verify.verifiedNativeRepoV1({}),publicFile);
  console.log("Two production installer executions preserved the verified dispatcher and current receipt");
});
