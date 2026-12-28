#!/usr/bin/env repo
/** 📤️ Publishes the browser module of a component relinked from a frozen tree (argv 5: that tree, argv 6: component wasm, argv 7: describe output, argv 8: earlier sources.json naming the source rows), or of an already published component model: transpile (stage cache), optimize (honours `SEMIO_WASM_OPT`), bridge, receipts, probe and publication, without Cargo. argv: <plugin> <crate path> <stage cache folder> <work folder>. */
import { createHash } from "node:crypto";
import { copyFileSync, cpSync, createReadStream, existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { BundleScript, ScriptRouter, findWorkspaceRoot, receiveScriptProcessInvocation, runScriptMain } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { linkedComponentPaths } from "./linked-component-paths.ts";

const root = findWorkspaceRoot(import.meta.dirname);

class PublishScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const [pluginId, cratePath, stages, work, tree, wasm, described, earlier] = segments;
    if (!pluginId || !cratePath || !stages || !work) throw Error("usage: publish <plugin> <crate path> <stage cache folder> <work folder>");
    const invocation = this.invocation, control = scriptCompilerAdmissionControlV1(invocation, "components:publish", 0);
    const plugin = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
    const { withRepositoryCompilerRuntimeEntriesV1 } = await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts");
    const { readNativeCallerAuthorityV1 } = await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts");
    const { componentStageTargetV1 } = await import(`${plugin}/🖨️describe/🧩️component-stage/🟦️.ts`);
    const { transpileComponentModulesV1, optimizeComponentCoresV1, publishComponentBrowserV1 } = await import(`${plugin}/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts`);
    const { stageCacheV1 } = await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts");
    const { codeRoot, original } = readNativeCallerAuthorityV1(invocation.capabilities);
    const { componentSourcesV1, parseComponentSourcesV1 } = await import(`${plugin}/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts`);
    const { componentReceiptValueV1, encodeComponentReceiptV1 } = await import(`${plugin}/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts`);
    const digest = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
    await withRepositoryCompilerRuntimeEntriesV1(codeRoot, invocation, control, async () => {
      const directory = resolve(work), source = resolve(tree!), component = resolve(wasm!);
      rmSync(directory, { recursive: true, force: true });
      mkdirSync(directory, { recursive: true });
      const priorPaths = parseComponentSourcesV1(readFileSync(earlier!, "utf8")).rows.map(([path]) => path);
      const depInfo = process.env.RASTER_LINK_DEP_INFO, compilerRoot = process.env.RASTER_LINK_SOURCE_ROOT;
      if (Boolean(depInfo) !== Boolean(compilerRoot)) throw Error("The linked dep-info and its compiler source root must be supplied together");
      const linked = depInfo && compilerRoot ? linkedComponentPaths(source, compilerRoot, readFileSync(depInfo, "utf8")) : [];
      const paths = new Set([...priorPaths, ...linked]);
      console.log(`source receipt: ${linked.length} linked paths, ${paths.size - priorPaths.length} new rows`);
      const rows = [...paths].map(path => [path, existsSync(join(source, path)) ? digest(readFileSync(join(source, path))) : null] as const);
      const sources = componentSourcesV1(rows), previous = JSON.parse(readFileSync(join(dirname(earlier!), "🧾️receipt.json"), "utf8"));
      const wasmBytes = statSync(component).size, wasmHash = createHash("sha256");
      for await (const chunk of createReadStream(component)) wasmHash.update(chunk);
      const wasmSha256 = wasmHash.digest("hex"), semanticDescriptorSha256 = digest(readFileSync(join(described!, "🛂️.descriptor.semio")));
      const sourceTreeDigest = sources.sourceTreeDigest;
      const profile = process.env.RASTER_LINK_PROFILE;
      const lock = process.env.RASTER_LINK_LOCK;
      const provenanceSha256 = digest(JSON.stringify({ wasmSha256, semanticDescriptorSha256, sourceTreeDigest, toolchain: previous.toolchain, profileSha256: profile ? digest(readFileSync(profile)) : null, lockSha256: lock ? digest(readFileSync(lock)) : null }));
      const receipt = componentReceiptValueV1({ ...previous, wasmSha256, wasmBytes, semanticDescriptorSha256, sourceTreeDigest, provenanceSha256 });
      const receiptPath = join(directory, "🧾️component.json");
      writeFileSync(receiptPath, encodeComponentReceiptV1(receipt));
      const item = { invocation, repoRoot: root, target: componentStageTargetV1(root, join(root, cratePath, "Cargo.toml")), deliverable: Object.freeze({ profile: original.buildMode, directory, wasm: component, receipt: receiptPath }), cache: stageCacheV1(resolve(stages)), work: directory, environment: { ...process.env }, control };
      const model = { receipt, sources };
      console.log("transpile");
      const transpiled = await transpileComponentModulesV1(item);
      console.log("optimize");
      const optimized = await optimizeComponentCoresV1(item, transpiled);
      console.log(`publish optimization=${optimized ? "applied" : "omitted"}`);
      const named = process.env.NAMED_ONLY;
      if (named) {
        if (!optimized) throw Error("a named module needs the optimised cores");
        cpSync(resolve(root, ".cache/b/p/m/browser/release/modules/🖨️raster"), named, { recursive: true });
        for (const { core } of optimized.cores) copyFileSync(join(optimized.directory, core), join(named, core));
        console.log(`named module ${named}`);
        return;
      }
      await publishComponentBrowserV1(item, transpiled, optimized, model.receipt, model.sources, (phase: any, body: any) => body(phase));
      console.log("published");
    });
  }
}

const router = new ScriptRouter(root, root).register("publish", PublishScript);
await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));
