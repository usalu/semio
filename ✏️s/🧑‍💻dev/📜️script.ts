#!/usr/bin/env repo
import{createIssuedResourceControlV1}from"../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {resolve} from "node:path";
import {readFileSync} from "node:fs";
import { receiveScriptProcessInvocation } from "../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { BundleScript, ScriptRouter } from "../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { typecheckRepositoryProjectV1 } from "../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏗️build/🟦️.ts";
import { runScriptMain } from "../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
class CompositionScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("composition-check accepts no arguments");
    const { sDevCompositionLawsV1 } = await import("./🧩️service-composition/🧪️tests/🔄️lifecycle/🟦️.ts");
    await sDevCompositionLawsV1();
  }
}
class SourceScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("source-check accepts no arguments");
    const { sDevCompositionOwnershipV1 } = await import("./🧩️service-composition/🧪️tests/🏷️ownership/🟦️.ts");
    await sDevCompositionOwnershipV1(this.repoRoot);
  }
}
class CatalogScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("catalog-check accepts no arguments");
    const { resolve } = await import("node:path");
    const { runOwnedCommand } = await import("../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts");
    await runOwnedCommand(process.execPath, [resolve(this.repoRoot, "node_modules/vitest/vitest.mjs"), "run", "--config", resolve(import.meta.dirname, "🧩️catalog/🧪️tests/🎚️config/🟦️.ts")], this.repoRoot, "specific-catalog", 300000, { env: { ...process.env, SEMIO_TEST_LEVEL: "long" } });
  }
}
class JackGraphScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("jack-graph-check accepts no arguments");
    const { resolve } = await import("node:path");
    const { runRepositoryCommand } = await import("../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏃️process/🟦️.ts");
    const suite = resolve(import.meta.dir, "🔱️trinity/🪆️graph/🧪️tests/🟦️.ts");
    const budget = { version: 1 as const, maximumElapsedMilliseconds: 120000, output: { maximumBytes: 134217728, maximumLines: 65536 } };
    await runRepositoryCommand(this.invocation, process.execPath, ["x", "tsc", suite, "--noEmit", "--strict", "--target", "ESNext", "--module", "ESNext", "--moduleResolution", "bundler", "--resolveJsonModule", "--allowImportingTsExtensions", "--esModuleInterop", "--skipLibCheck"], this.repoRoot, "specific-jack-graph:source", budget);
    await runRepositoryCommand(this.invocation, process.execPath, ["test", suite], this.repoRoot, "specific-jack-graph:tests", budget);
    console.log("[s-dev] checked retained Semio/Jack graph composition");
  }
}
class PlaygroundSessionScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length > 1 || (args[0] !== undefined && args[0] !== "check" && args[0] !== "preview")) throw new Error("Specific session accepts check or preview");
    const { sessionSchema: owning } = await import("./🧩️catalog/📦️packages/🟦️typescript/🎮️session/🟦️.ts");
    const { parsePlaygroundSessionPublicationRequestV1 } = await import("../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🎮️playground-session/🧬️schema/🟦️.ts");
    const { PlaygroundSessionGenerateScript, PlaygroundSessionPreviewScript } = await import("../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/🎮️playground-session/🏃️execution/🟦️.ts");
    const request = parsePlaygroundSessionPublicationRequestV1(owning);
    if (args[0] === "preview") await new PlaygroundSessionPreviewScript(this.root, this.repoRoot, this.invocation, request).run([]);
    else await new PlaygroundSessionGenerateScript(this.root, this.repoRoot, this.invocation, request).run(args);
  }
}
class CatalogPublicationTestScript extends BundleScript {
  async run(args:string[]):Promise<void>{
    if(args.length)throw new Error("catalog-publication-test accepts no arguments");
    const {runOwnedCommand}=await import("../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts");
    await runOwnedCommand(process.execPath,["test",resolve(this.repoRoot,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📣️publication/🧪️tests/🟦️.ts"),resolve(this.root,"🧩️catalog/📣️publication/🧪️tests/🟦️.ts"),resolve(this.root,"🧩️catalog/🌐️browser-host/🧪️tests/🟦️.ts"),resolve(this.repoRoot,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📣️publication/🏗️build/🧪️tests/🟦️.ts"),resolve(this.root,"🔁️rebuild/🧪️tests/🟦️.ts"),resolve(this.root,"🧩️catalog/🧪️tests/🧩️native-prerequisites/🟦️.ts"),resolve(this.root,"🧩️catalog/🧪️tests/🖍️draw-route/🟦️.ts"),resolve(this.root,"🧩️catalog/🧪️tests/🏗️preparation/🟦️.ts"),resolve(this.root,"🧩️catalog/🧪️tests/🌐️playground-site-dist/🟦️.ts")],this.repoRoot,"catalog-publication",120000,{signal:this.invocation.control.signal});
  }
}
/** 📦️ Verifies the specific catalog’s declared public package after its owning producer. */
class CatalogExportsTestScript extends BundleScript {
 async run(args:string[]):Promise<void>{
  if(args.length)throw new Error("Catalog public exports accept no arguments");
  const {runOwnedCommand}=await import("../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts"),control=createIssuedResourceControlV1(this.invocation,"catalog:public-exports",15000);
  await runOwnedCommand(process.execPath,["test",resolve(this.root,"🧩️catalog/🧪️tests/📦️public-exports/🟦️.ts")],this.repoRoot,"catalog:public-exports",15000,{control,signal:control.signal});
 }
}
/** 🤝️ The real-client end-to-end gate: spawns BOTH `.mcp.json` servers with the literal `command`/`args` a Claude Code or Cursor host uses, then drives the whole agent journey over stdio JSON-RPC against the pins this specific layer owns. `--folder <path>` binds an existing space instead of a throwaway one; the capability catalog always comes from the repo's installed plugin registry. */
class McpClientEndToEndScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    const flag = args.indexOf("--folder");
    if (flag >= 0 && !args[flag + 1]) throw new Error("usage: mcp-client-e2e [--folder <path>]");
    const { join } = await import("node:path");
    const { runMcpClientEndToEnd } = await import("../../🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🟦️typescript/🟦️.ts");
    const { withMcpClientWorkspaceV1 } = await import("../../🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🟦️typescript/📡️stdio/🎫️session/📦️published/🟦️.ts");
    const { SPECIFIC_MCP_CLIENT_E2E_PINS_V1 } = await import("./🤝️mcp-client-e2e/🟦️.ts");
    const { buildComponentClosureV1 } = await import("@semio-tech/framework-plugin/build/driver-stages");
    const { repositoryCargoNetworkV1 } = await import("@semio-tech/repo-lib/cargo");
    const { scriptCompilerAdmissionControlV1 } = await import("../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts");
    const { pluginId, inferencePluginId } = SPECIFIC_MCP_CLIENT_E2E_PINS_V1;
    await buildComponentClosureV1(this.repoRoot, new Set([pluginId, inferencePluginId]), {
      invocation: this.invocation,
      control: scriptCompilerAdmissionControlV1(this.invocation, "mcp:client-e2e-models", 0),
      network: repositoryCargoNetworkV1(this.invocation, this.repoRoot),
      facet: "model",
    });
    const phase=createIssuedResourceControlV1(this.invocation,"mcp:client-e2e",360_000);
    const run=async(folder:string,control:import("../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts").ResourceLeaseControl)=>{
      console.log(`[mcp-client-e2e] workspace folder ${folder}`);
      const steps=await runMcpClientEndToEnd(this.repoRoot,folder,SPECIFIC_MCP_CLIENT_E2E_PINS_V1,this.invocation,control);
      for(const step of steps)console.log(`${step.ok?"PASS":"FAIL"}  ${step.step} — ${step.detail}`);
      const failed=steps.filter(step=>!step.ok);
      console.log(`mcp-client-e2e: ${steps.length-failed.length}/${steps.length} steps green over the two real .mcp.json servers.`);
      if(failed.length)throw new Error(`mcp-client-e2e: ${failed.length} step(s) red: ${failed.map(step=>step.step).join(", ")}`);
    };
    const selected=args[flag+1];
    if(flag>=0){if(!selected)throw new Error("Selected MCP workspace required");await run(join(this.repoRoot,selected),phase);}else await withMcpClientWorkspaceV1(this.invocation,phase,run);
  }
}
class StdioFormatClaimsScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length > 1 || (args[0] !== undefined && args[0] !== "check" && args[0] !== "preview")) throw new Error("stdio-format-claims accepts check or preview");
    const { STDIO_FORMAT_CLAIMS_PATH, stdioFormatClaimsTextV1 } = await import("../🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🧭️format-claims/📜️generate.ts");
    const { mkdirSync, readFileSync, writeFileSync, existsSync } = await import("node:fs");
    const { dirname } = await import("node:path");
    const target = resolve(this.repoRoot, STDIO_FORMAT_CLAIMS_PATH);
    const text = stdioFormatClaimsTextV1(this.repoRoot);
    if (args[0] === "preview") {
      console.log(`[s-dev] stdio format claims preview: ${STDIO_FORMAT_CLAIMS_PATH} (${Buffer.byteLength(text)} bytes)`);
      return;
    }
    if (args[0] === "check") {
      if (!existsSync(target) || readFileSync(target, "utf8") !== text) throw new Error(`stdio-format-claims is stale: run the generate-stdio-format-claims target (${STDIO_FORMAT_CLAIMS_PATH})`);
      console.log("[s-dev] stdio format claims are current");
      return;
    }
    mkdirSync(dirname(target), { recursive: true });
    if (!existsSync(target) || readFileSync(target, "utf8") !== text) writeFileSync(target, text);
    console.log(`[s-dev] generated ${STDIO_FORMAT_CLAIMS_PATH}`);
  }
}
/** 🪁️ `typecheck` — every TypeScript source of `✏️s/` (all plugins, modules and the dev layer) against the compiler in one program (`../tsconfig.json`), so no plugin package needs a `tsconfig.json` of its own. */
class TypecheckScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    await typecheckRepositoryProjectV1({ workspace: this.repoRoot, invocation: this.invocation, control: createIssuedResourceControlV1(this.invocation, "typecheck:entry", 0), cwd: this.root, project: "../tsconfig.json", owner: "s:typescript", args, timeoutMs: 1_800_000 });
  }
}
const router = new ScriptRouter(import.meta.dir,resolve(import.meta.dir,"../..")).register("composition-check", CompositionScript).register("mcp-client-e2e", McpClientEndToEndScript).register("source-check", SourceScript).register("catalog-check", CatalogScript).register("catalog-publication-test",CatalogPublicationTestScript).register("catalog-exports-test",CatalogExportsTestScript).register("jack-graph-check", JackGraphScript).register("playground-session", PlaygroundSessionScript).register("stdio-format-claims", StdioFormatClaimsScript).register("typecheck", TypecheckScript);
await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));
