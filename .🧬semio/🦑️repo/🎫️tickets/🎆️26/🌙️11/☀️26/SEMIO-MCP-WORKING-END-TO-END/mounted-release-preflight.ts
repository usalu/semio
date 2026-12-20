import assert from "node:assert/strict";
import { resolve } from "node:path";

const root = process.cwd();
const compiler = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler";
const routing = "🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
const budget = resolve(root, compiler, "../📦️budget/🟦️.ts");
const storage = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts";
const { receiveOrOpenScriptProcessInvocationV1, createIssuedResourceControlV1 } = await import(resolve(root, routing));
const { requireRepositoryCompilerCaseV1 } = await import(resolve(root, compiler, "🔠️case.ts"));
const { repositoryPartitionBaseDirectoryV1 } = await import(budget);
const { nativeStorageBackendOfDirectoryV1 } = await import(resolve(root, storage));

assert.equal(process.platform, "darwin");
const directory = repositoryPartitionBaseDirectoryV1(root, "rust");
assert.equal(nativeStorageBackendOfDirectoryV1(directory, { platform: process.platform }).id, "mounted-image");
await receiveOrOpenScriptProcessInvocationV1(process.env, "semio-mcp:mounted-release-preflight", async invocation => {
  const control = createIssuedResourceControlV1(invocation, "semio-mcp:compiler-case", 15_000);
  await requireRepositoryCompilerCaseV1(root, control, process.platform, () => false);
});
console.log(`Release preparation accepted the mounted APFS compiler partition at ${directory}`);
