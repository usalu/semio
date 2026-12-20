import { statfsSync } from "node:fs";
import { resolve } from "node:path";

const workspace = process.cwd();
const budgetPath = resolve(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget");
const routingPath = resolve(workspace, "🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts");
const { receiveOrOpenScriptProcessInvocationV1, createIssuedResourceControlV1 } = await import(routingPath);
const { repositoryCacheBudgetV1, requireRepositoryCachePartitionV1 } = await import(resolve(budgetPath, "🟦️.ts"));
const { withRepositoryCacheStoreV1 } = await import(resolve(budgetPath, "📥️opening/🏪️store/🟦️.ts"));

await receiveOrOpenScriptProcessInvocationV1(process.env, "semio-mcp:products-prepare", invocation => {
  const control = createIssuedResourceControlV1(invocation, "semio-mcp:products-prepare", 180_000);
  return withRepositoryCacheStoreV1(workspace, "products", invocation, control, async store => {
    await store.verify();
    const partition = requireRepositoryCachePartitionV1(repositoryCacheBudgetV1(workspace), "products");
    const filesystem = statfsSync(store.root, { bigint: true });
    console.log(JSON.stringify({
      partition: partition.directory,
      root: store.root,
      admittedBytes: partition.capacityBytes,
      filesystemBytes: (filesystem.bsize * filesystem.blocks).toString(),
    }));
  });
});
