import { join } from "node:path";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { withRepositoryWasmPackageV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🕸️wasm/👓️reading/🟦️.ts";
import spatial from "../../../../../../🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧬️schema/📦️wasm.json" with { type: "json" };

/** 🧪️ Holds the exact published spatial session throughout a CAD test run. */
export async function withCadSpatialTestPackageV1<T>(invocation: Parameters<typeof withRepositoryWasmPackageV1>[0], run: () => Promise<T>): Promise<T> {
  return withRepositoryWasmPackageV1(invocation, scriptCompilerAdmissionControlV1(invocation, "cad:spatial-test", 0), { version: 1, sourceOwner: spatial.sourceOwner }, async package_ => {
    if (package_.packageName !== spatial.packageName || !package_.fileDigests[spatial.entry] || !package_.fileDigests[spatial.wasm] || process.env.SEMIO_CAD_SPATIAL_SESSION) throw Error("Exact owned CAD spatial test package required");
    process.env.SEMIO_CAD_SPATIAL_SESSION = JSON.stringify({ version: 1, entry: join(package_.path, spatial.entry), wasm: join(package_.path, spatial.wasm), entryDigest: package_.fileDigests[spatial.entry], wasmDigest: package_.fileDigests[spatial.wasm] });
    try { return await run(); } finally { delete process.env.SEMIO_CAD_SPATIAL_SESSION; await package_.recheck(); }
  });
}
