import { randomBytes } from "node:crypto";
import { join } from "node:path";
import { scriptInvocationEnvironment, type ScriptInvocation } from "@semio-tech/process/routing";
import type { ResourceLeaseControl } from "@semio-tech/process/leases";
import { captureOwnedCommandResultV1 } from "@semio-tech/process/owned-execution";
import { ensureDevServe } from "../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚀️local-hub/🏃️execution/🟦️.ts";
import { freeLoopbackPort, startLocalHub, waitForReadiness, withLocalHubHostTaskV1, withBuiltLocalHubHostV1, TRUSTED_CATALOG_READINESS_STALL_BOUND_MS } from "../../🚀️local-bootstrap/🏃️execution/🟦️.ts";
import { withMaterializedTrustedCatalogBundleV1 } from "../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts";
import { validateAndPublishTrustedStdioGisCandidate } from "../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🟦️.ts";
import { trustedBootstrapSelectPackages } from "../../🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";

/** 🏠️ Runs the normal authenticated matrix against a private, owned loopback Hub and shell. */
export function withLocalIoMatrixHubV1(invocation: ScriptInvocation, control: ResourceLeaseControl, repoRoot: string, outDir: string, locale: "en" | "de", run: (baseUrl: string, hubUrl: string, email: string, password: string, phase: ResourceLeaseControl) => Promise<void>): Promise<void> {
  return withBuiltLocalHubHostV1(invocation, control, (host, initial) => {
    for (const name of ["OS_HUB_STORAGE_BACKEND", "OS_HUB_DIRECTORY_BACKEND"]) if (initial.environment[name] && initial.environment[name] !== "sqlite") throw new Error(`Local I/O matrix requires private SQLite storage: ${name}`);
    if (initial.environment.OS_HUB_ADMIN_DIR) throw new Error("Local I/O matrix cannot use an external admin directory");
    return withMaterializedTrustedCatalogBundleV1(host, initial.control, trustedBootstrapSelectPackages("stdio,stdio-office,gis"), async (receipt, phase) => {
    await validateAndPublishTrustedStdioGisCandidate(host, phase, receipt);
    return withLocalHubHostTaskV1(host, phase, async context => {
    const email = `io-matrix-${randomBytes(12).toString("hex")}@example.org`;
    const password = randomBytes(32).toString("base64url");
    const result = await captureOwnedCommandResultV1(context.binaryPath, ["credential", "set", "--email", email, "--display-name", "IO Matrix"], context.root, { control: context.control, env: scriptInvocationEnvironment(invocation, { ...context.environment, OS_HUB_DATA: context.dataRoot, OS_HUB_STORAGE_BACKEND: "sqlite", OS_HUB_DIRECTORY_BACKEND: "sqlite" }), input: { version: 1, text: password }, output: { maximumBytes: 65536, maximumLines: 128 } });
    if (result.status !== 0 || result.signal !== null) throw new Error("Local I/O matrix credential provisioning failed");
    const hub = await startLocalHub(host, [{ profileId: "io-matrix", subject: "io-matrix", displayName: "IO Matrix", allowedClientClasses: ["native", "mcp"] }], { capture: true, credentialSignIn: true });
    await waitForReadiness(hub, false, TRUSTED_CATALOG_READINESS_STALL_BOUND_MS);
    const hubUrl = `http://127.0.0.1:${hub.port}`;
    const port = await freeLoopbackPort();
    const serve = await ensureDevServe({ repoRoot, port, hubUrl, locale, profile: "release", signal: context.control.signal, logPath: join(outDir, `local-hub-serve-${port}.log`) });
    if (serve.reused) throw new Error("Local I/O matrix requires its own shell");
    try { await run(serve.url, hubUrl, email, password, context.control); } finally { await serve.stop(); }
    });
    });
  }, { snapshotSources: true });
}
