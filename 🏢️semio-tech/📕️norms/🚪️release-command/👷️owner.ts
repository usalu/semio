import { join, resolve } from "node:path";
import { BundleScript } from "../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { readOwnedBuildInvocationV1 } from "../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts";
import { normsReleaseRequestV1 } from "./🟦️.ts";

/** 📕️ Runs one declared Norms release stage under its original repository request. */
export class NormsReleaseScriptV1 extends BundleScript {
  async run(args: string[]): Promise<void> {
    const request = normsReleaseRequestV1(args);
    if (!request) throw Error("Usage: dev norms-release <stage> [source-cut-digest]");
    const original = readOwnedBuildInvocationV1(this.repoRoot, this.invocation, ["dev", "norms-release", ...args]);
    const workspace = resolve(import.meta.dirname, "../../..");
    if (original.buildMode !== "release" || resolve(this.repoRoot) !== workspace) throw Error("Exact Norms release Original and workspace required");
    const output = resolve(workspace, process.env.SEMIO_NORMS_OUTPUT_ROOT ?? ".out/norms"), published = join(output, process.env.SEMIO_NORMS_SITE ?? "site");
    const { runNormsRelease } = await import("../📜️release.ts");
    await runNormsRelease(request.stage, request.sourceCutDigest, published, this.invocation);
  }
}
