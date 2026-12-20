import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { withHeldMcpCheckoutV1, requireHeldMcpCheckoutV1 } from "../mcp-checkout.ts";

test("MCP checkout is held by its original invocation and expires with its scope", async () => {
  const generated = resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated");
  mkdirSync(generated, { recursive: true });
  const box = realpathSync(mkdtempSync(join(generated, "mcp-cut-"))), workspace = join(box, "workspace"), previous = process.env.SEMIO_LAND_CACHE;
  process.env.SEMIO_LAND_CACHE = join(box, "cache");
  mkdirSync(workspace); writeFileSync(join(workspace, "Cargo.toml"), "[workspace]\n");
  const processRoot = resolve("🧰️framework/🔨️modules/🏃️process"), library = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
  const { captureCheckoutSnapshotV1 } = await import(join(processRoot, "🏗️build/📸️checkout-snapshot/🟦️.ts"));
  const routing = await import("@semio-tech/process/routing");
  const { createNativeBuildCallerCapabilitiesV1 } = await import(join(library, "🏗️build/📥️caller/🟦️.ts"));
  const {withOrdinaryDescriptorLaneV1}=await import(join(library,"⚡️caching/📦️artifacts/🏗️native-build/📸️ordinary-lane/🟦️.ts"));
  const {requireHeldSourceCutV1}=await import(join(library,"⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts"));
  try {
    const snapshot = await captureCheckoutSnapshotV1({ workspace, entries: ["Cargo.toml"] });
    const capabilities = createNativeBuildCallerCapabilitiesV1(workspace, ["dev", "mcp", "stdio", "os"], "nx", { SEMIO_BUILD_MODE: "release" });
    await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({ version: 1, owner: "test:mcp-cut", maximumElapsedMilliseconds: 20000 }, capabilities, Date.now()), async invocation => {
      const control = routing.createIssuedResourceControlV1(invocation, "mcp-cut", 0), child = routing.createRequestedIssuedResourceControlV1(control, 0), sibling = routing.createIssuedResourceControlV1(invocation, "other", 0);
      let expired: unknown;
      await withHeldMcpCheckoutV1(workspace, invocation, control, snapshot.root, async handle => {
        expired = handle;
        expect(requireHeldMcpCheckoutV1(handle, invocation, child)).toEqual({ workspace, sourceRoot: snapshot.root, sourceDigest: snapshot.digest, mode: "release" });
        const cut=requireHeldMcpCheckoutV1(handle,invocation,child);
        await expect(requireHeldSourceCutV1({producer:"artifact"},invocation,child,true)).rejects.toThrow();
        let expiredLane:unknown;
        await withOrdinaryDescriptorLaneV1(workspace,cut.sourceRoot,cut.sourceDigest,invocation,child,async lane=>{
          expiredLane=lane;
          expect(await requireHeldSourceCutV1({producer:"artifact",ordinarySourceCut:lane},invocation,child,true)).toEqual({sourceRoot:snapshot.root,sourceCutDigest:snapshot.digest});
          await expect(requireHeldSourceCutV1({producer:"artifact",ordinarySourceCut:lane},invocation,sibling,true)).rejects.toThrow();
        });
        await expect(requireHeldSourceCutV1({producer:"artifact",ordinarySourceCut:expiredLane},invocation,child,true)).rejects.toThrow();
        await expect(withOrdinaryDescriptorLaneV1(workspace,cut.sourceRoot,"f".repeat(64),invocation,child,async()=>{})).rejects.toThrow();
        expect(() => requireHeldMcpCheckoutV1({}, invocation, child)).toThrow();
        expect(() => requireHeldMcpCheckoutV1(handle, {} as never, child)).toThrow();
        expect(() => requireHeldMcpCheckoutV1(handle, invocation, sibling)).toThrow();
        await routing.withContainedScriptInvocationV1(invocation, async alias => { expect(() => requireHeldMcpCheckoutV1(handle, alias, child)).toThrow(); });
      });
      expect(() => requireHeldMcpCheckoutV1(expired, invocation, control)).toThrow();
      await expect(withHeldMcpCheckoutV1(workspace, invocation, control, workspace, async () => {})).rejects.toThrow();
      const stop = new AbortController(), cancelled = routing.createIssuedResourceControlV1(invocation, "cancelled", 0, stop.signal);
      await expect(withHeldMcpCheckoutV1(workspace, invocation, cancelled, snapshot.root, async handle => { stop.abort(); expect(() => requireHeldMcpCheckoutV1(handle, invocation, cancelled)).toThrow(); })).rejects.toThrow();
    });
  } finally {
    if (previous === undefined) delete process.env.SEMIO_LAND_CACHE; else process.env.SEMIO_LAND_CACHE = previous;
    rmSync(box, { recursive: true, force: true });
  }
}, 30000);

