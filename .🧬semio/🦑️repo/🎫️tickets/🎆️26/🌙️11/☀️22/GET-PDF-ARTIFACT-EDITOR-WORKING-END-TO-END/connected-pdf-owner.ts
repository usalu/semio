import { mkdir, readFile } from "node:fs/promises";
import { isDeepStrictEqual } from "node:util";
import { productFingerprint } from "./browser-fingerprint.ts";
import { buildSnapshotMcpArtifact, matchesSnapshotExecutable } from "./connected-pdf-source.ts";
import { requireFreshConnectedRequestV1, withFreshConnectedSourceV1 } from "./connected-pdf-fresh.ts";
import { connectedPdfFactoryGroupsV1, withConnectedCatalogV1 } from "./connected-pdf-catalog.ts";
import { join } from "node:path";
import { MCP_BINARY_NAME } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️binary/🟦️.ts";
import { buildMcpArtifactV1, MCP_MANIFEST_REL } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "@semio-tech/process/compiler-capacity";
import { runOwnedCommand } from "@semio-tech/process/owned-execution";
import { BundleScript, ScriptRouter, receiveScriptProcessInvocation, runScriptMain, scriptResourceProcessEnvironmentV1 } from "@semio-tech/process/routing";
import { CARGO_ADMISSION_PROVIDER_V1, withAdmittedPublishedCargoExecutableV1 } from "@semio-tech/process/cargo-test";
import { readNativeCallerAuthorityV1 } from "@semio-tech/repo-lib/artifacts";
import { withRepositoryPublishedCargoExecutableV1 } from "@semio-tech/repo-lib/cargo";
import { loadScriptProviderV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔌️providers/🟦️.ts";
import { ARTIFACT_STAGING_PROVIDER_V1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🔌️provider/🟦️.ts";
import { CARGO_WORKSPACE_PROVIDER_V1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🟦️.ts";
import { validateAndPublishTrustedStdioGisCandidate } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🟦️.ts";
import { withMaterializedTrustedCatalogBundleV1 } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts";
import { withPublishedRetainedMixedCatalogV1 } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🧩️mixed/📮️publication/🟦️.ts";
import { componentSnapshotFactoryRostersV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🟦️.ts";
import { trustedBootstrapSelectPackages } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";
import { withBuiltLocalHubHostV1, withLocalHubHostTaskV1, withRetainedLocalHubSourceV1 } from "../../../../../../../🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts";
import { ensureInfiniteFontPublicationV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🔤️fonts/🛠️preparation/🟦️.ts";
import { pdfTicketOutputV1 } from "./connected-output.ts";

/** 🧷️ Retains the canonical Hub and catalog throughout the isolated connected PDF journey. */
class ConnectedPdfOwner extends BundleScript {
  async run(args: string[], retainedSource?: string, freshCatalog = false): Promise<void> {
    if (args.length > 1 || (args[0] !== undefined && args[0] !== "--auth-only")) throw new Error("Expected no argument or --auth-only");
    if (readNativeCallerAuthorityV1(this.invocation.capabilities).original.buildMode !== "release") throw new Error("Connected PDF requires release authority from SEMIO_BUILD_MODE=release");
    const authOnly = args[0] === "--auth-only";
    const sourceOptions = process.env.PDF_CONNECTED_SNAPSHOT_SOURCES === "1" ? { snapshotSources: true } as const : undefined;
    const sourceRoot = retainedSource ?? process.env.PDF_CONNECTED_SOURCE_ROOT;
    if (sourceRoot && (sourceOptions || authOnly)) throw new Error("A retained native release source requires the full snapshot-only journey");
    const mcpName = process.platform === "win32" ? `${MCP_BINARY_NAME}.exe` : MCP_BINARY_NAME;
    const phase = scriptCompilerAdmissionControlV1(this.invocation, "pdf:connected", 0);
    const selection = trustedBootstrapSelectPackages("stdio,stdio-pdf,gis,space");
    const generated = await pdfTicketOutputV1(this.invocation, import.meta.dir);
    await mkdir(generated, { recursive: true });
    let activationRoot: string | undefined;
    let mcpPublication: Awaited<ReturnType<typeof buildSnapshotMcpArtifact>> | undefined;
    if (!authOnly) {
      const proofPath = process.env.PDF_CONNECTED_COMPONENT_PROOF;
      if (!proofPath) throw new Error("Connected PDF requires the verified browser component receipt");
      activationRoot = process.env.PDF_CONNECTED_REUSE_ACTIVATION_ROOT ?? (await readFile(join(generated, "connected-activation-root"), "utf8")).trim();
      const proof = JSON.parse(await readFile(proofPath, "utf8"));
      if (!isDeepStrictEqual(proof.files, await productFingerprint(join(activationRoot, "modules", "📘️stdio-pdf")))) throw new Error("Connected PDF activation differs from the verified browser component receipt");
      if (sourceRoot) {
        mcpPublication = await buildSnapshotMcpArtifact(this.repoRoot, sourceRoot, this.invocation, phase, mcpName);
        console.log("Verified native MCP publication for " + sourceRoot);
      } else {
        await buildMcpArtifactV1(this.repoRoot, this.invocation, phase, undefined, sourceOptions);
      }
    }
    await ensureInfiniteFontPublicationV1(this.repoRoot, this.invocation, "release");
    await withBuiltLocalHubHostV1(this.invocation, phase, (host, context) =>
      withConnectedCatalogV1(freshCatalog, host, context.control, selection, {
        live: withMaterializedTrustedCatalogBundleV1,
        mixed: (host, phase, selection, consume) => withRetainedLocalHubSourceV1(host, phase, source => {
          const groups = connectedPdfFactoryGroupsV1(selection, ids => componentSnapshotFactoryRostersV1(source.root, ids));
          return withPublishedRetainedMixedCatalogV1(host, phase, selection, groups, (_published, actual) => consume(actual));
        }),
        publishLive: validateAndPublishTrustedStdioGisCandidate,
      }, async actualPhase => {
        await withLocalHubHostTaskV1(host, actualPhase, async owned => {
          const run = async (control: typeof owned.control, binary?: string) => {
            const env = scriptResourceProcessEnvironmentV1(control, { ...process.env, ...owned.environment, PDF_CONNECTED_HUB_BIN: owned.binaryPath, PDF_CONNECTED_CATALOG_ROOT: owned.dataRoot, PDF_CONNECTED_ASSETS_ROOT: activationRoot, SEMIO_OS_MCP_BIN: binary });
            await runOwnedCommand(process.execPath, [join(import.meta.dir, "run-connected-pdf-native.ts"), ...args], readNativeCallerAuthorityV1(this.invocation.capabilities).codeRoot, "pdf:connected", 0, { env, control, deadline: control, signal: control.signal });
          };
          if (authOnly) return run(owned.control);
          if (!sourceRoot || !mcpPublication) {
            return withAdmittedPublishedCargoExecutableV1(MCP_MANIFEST_REL, mcpName, this.repoRoot, "release", this.invocation, owned.control, (artifact, control) => run(control, artifact.path));
          }
          const { manifest, binding } = mcpPublication;
          return withRepositoryPublishedCargoExecutableV1(manifest, mcpName, this.repoRoot, "release", this.invocation, owned.control, (artifact, control) => {
            if (!matchesSnapshotExecutable(binding, artifact.receipt)) throw new Error("Current MCP publication differs from its completed snapshot compiler output");
            return run(control, artifact.path);
          }, { sourceRoot });
        });
      }), sourceRoot ? { snapshotSourceRoot: sourceRoot } : sourceOptions);
  }
}

/** 📸️ Holds one fresh managed checkout cut across the complete connected journey. */
class FreshConnectedPdfOwner extends ConnectedPdfOwner {
  async run(args: string[]): Promise<void> {
    requireFreshConnectedRequestV1(args, process.env);
    if (readNativeCallerAuthorityV1(this.invocation.capabilities).original.buildMode !== "release") throw new Error("Connected PDF requires release authority from SEMIO_BUILD_MODE=release");
    const phase = scriptCompilerAdmissionControlV1(this.invocation, "pdf:connected-source", 0);
    await withFreshConnectedSourceV1(this.repoRoot, phase.signal, source => super.run(args, source, true));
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

const router = new ScriptRouter(import.meta.dir).register("run", ConnectedPdfOwner).register("run-fresh", FreshConnectedPdfOwner).register("check-authority", ConnectedPdfAuthorityCheck);
await receiveScriptProcessInvocation(process.env, invocation => runScriptMain(router, { invocation, defaultCommand: "run" }));
