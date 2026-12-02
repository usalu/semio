import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { MCP_BINARY_NAME } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️binary/🟦️.ts";
import { buildMcpArtifactV1, MCP_MANIFEST_REL } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "@semio-tech/process/compiler-capacity";
import { runOwnedCommand } from "@semio-tech/process/owned-execution";
import { BundleScript, ScriptRouter, receiveScriptProcessInvocation, runScriptMain, scriptResourceProcessEnvironmentV1 } from "@semio-tech/process/routing";
import { CARGO_ADMISSION_PROVIDER_V1, withAdmittedPublishedCargoExecutableV1 } from "@semio-tech/process/cargo-test";
import { readNativeCallerAuthorityV1 } from "@semio-tech/repo-lib/artifacts";
import { loadScriptProviderV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔌️providers/🟦️.ts";
import { ARTIFACT_STAGING_PROVIDER_V1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🔌️provider/🟦️.ts";
import { CARGO_WORKSPACE_PROVIDER_V1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🟦️.ts";
import { validateAndPublishTrustedStdioGisCandidate } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🟦️.ts";
import { withMaterializedTrustedCatalogBundleV1 } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts";
import { trustedBootstrapSelectPackages } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";
import { withBuiltLocalHubHostV1, withLocalHubHostTaskV1 } from "../../../../../../../🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts";

/** 🧷️ Retains the canonical Hub and catalog throughout the isolated connected PDF journey. */
class ConnectedPdfOwner extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length > 1 || (args[0] !== undefined && args[0] !== "--auth-only")) throw new Error("Expected no argument or --auth-only");
    if (readNativeCallerAuthorityV1(this.invocation.capabilities).original.buildMode !== "release") throw new Error("Connected PDF requires release authority from SEMIO_BUILD_MODE=release");
    const authOnly = args[0] === "--auth-only";
    const phase = scriptCompilerAdmissionControlV1(this.invocation, "pdf:connected", 0);
    const selection = trustedBootstrapSelectPackages("stdio,stdio-pdf,gis,space");
    await mkdir(join(import.meta.dir, "🗑️generated"), { recursive: true });
    if (!authOnly) await buildMcpArtifactV1(this.repoRoot, this.invocation, phase);
    await withBuiltLocalHubHostV1(this.invocation, phase, (host, context) =>
      withMaterializedTrustedCatalogBundleV1(host, context.control, selection, async (receipt, actualPhase) => {
        await validateAndPublishTrustedStdioGisCandidate(host, actualPhase, receipt);
        await withLocalHubHostTaskV1(host, actualPhase, async owned => {
          const run = async (control: typeof owned.control, binary?: string) => {
            const env = scriptResourceProcessEnvironmentV1(control, { ...process.env, ...owned.environment, PDF_CONNECTED_HUB_BIN: owned.binaryPath, PDF_CONNECTED_CATALOG_ROOT: owned.dataRoot, SEMIO_OS_MCP_BIN: binary });
            await runOwnedCommand(process.execPath, [join(import.meta.dir, "run-connected-pdf-native.ts"), ...args], owned.workspace, "pdf:connected", 0, { env, control, deadline: control, signal: control.signal });
          };
          if (authOnly) return run(owned.control);
          const name = process.platform === "win32" ? `${MCP_BINARY_NAME}.exe` : MCP_BINARY_NAME;
          await withAdmittedPublishedCargoExecutableV1(MCP_MANIFEST_REL, name, this.repoRoot, "release", this.invocation, owned.control, (artifact, control) => run(control, artifact.path));
        });
      }));
  }
}

/** 🛂️ Checks the managed caller and its native providers without acquiring or building artifacts. */
class ConnectedPdfAuthorityCheck extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("Authority check accepts no arguments");
    const authority = readNativeCallerAuthorityV1(this.invocation.capabilities);
    if (authority.repositoryRoot !== this.repoRoot) throw new Error("Original repository authority required");
    if (authority.original.buildMode !== "release") throw new Error("Connected PDF requires release authority from SEMIO_BUILD_MODE=release");
    await Promise.all([loadScriptProviderV1(CARGO_ADMISSION_PROVIDER_V1), loadScriptProviderV1(ARTIFACT_STAGING_PROVIDER_V1), loadScriptProviderV1(CARGO_WORKSPACE_PROVIDER_V1)]);
    console.log("Connected PDF repository release authority and providers accepted");
  }
}

const router = new ScriptRouter(import.meta.dir).register("run", ConnectedPdfOwner).register("check-authority", ConnectedPdfAuthorityCheck);
await receiveScriptProcessInvocation(process.env, invocation => runScriptMain(router, { invocation, defaultCommand: "run" }));
