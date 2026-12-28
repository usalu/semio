import { test, expect } from "bun:test";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { privateRepositoryWorkspaceV1 } from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧫️private-repository/🟦️.ts";
import { withRepositoryCacheStoreV1 } from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import { acquireResourceLease } from "@semio-tech/process/leases";
import { createIssuedResourceControlV1, withHandledScriptInvocationSignalV1 } from "../../../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runtimeAssetStageTrees } from "../../🟦️.ts";
import { publishCanvasRuntimeAssetsV1 } from "../🟦️.ts";

test("Canvas publication stages declared bytes in the private managed store", async () => {
  const repository = await privateRepositoryWorkspaceV1();
  const mode = "prototype";
  const inputs = new Set(runtimeAssetStageTrees(repository.root, mode).flatMap(tree => tree.files.map(file => file.source)));
  for (const source of inputs) {
    const path = join(repository.root, source);
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, "fixture:" + source + "\n");
  }
  await repository.invoke(async invocation => {
    await publishCanvasRuntimeAssetsV1(repository.root, invocation, mode);
    let firstTree: ReturnType<typeof runtimeAssetStageTrees>[number] | undefined;
    await withRepositoryCacheStoreV1(repository.root, "products", invocation, createIssuedResourceControlV1(invocation, "canvas:test-read", 0), async store => {
      firstTree = runtimeAssetStageTrees(store.root, mode)[0];
      for (const tree of runtimeAssetStageTrees(store.root, mode)) for (const file of tree.files) {
        expect(await readFile(join(tree.root, file.name), "utf8")).toBe("fixture:" + file.source + "\n");
      }
    });
    const tree = firstTree!, file = tree.files[0]!;
    await writeFile(join(repository.root, file.source), "replacement");
    const control = createIssuedResourceControlV1(invocation, "canvas:test-reader", 0);
    const reader = await acquireResourceLease({ directory: join(repository.root, ".cache/b/l/m/data"), resource: "artifact:" + tree.root, mode: "shared", control, signal: control.signal });
    const cancellation = new AbortController();
    try {
      const pending = withHandledScriptInvocationSignalV1(invocation, cancellation.signal, child => publishCanvasRuntimeAssetsV1(repository.root, child, mode));
      await Bun.sleep(1000);
      cancellation.abort(Error("fixture cancellation"));
      expect((await pending).status).toBe("cancelled");
      expect(await readFile(join(tree.root, file.name), "utf8")).toBe("fixture:" + file.source + "\n");
    } finally { reader.release(); }
  }, { maximumElapsedMilliseconds: 110000 });
}, 120000);
