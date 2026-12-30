import { readFileSync, statSync } from "node:fs";
import { createHash } from "node:crypto";
import { isAbsolute } from "node:path";
import { parseGeneratedCatalogProjectionV1, type GeneratedCatalogProjection } from "@semio-tech/plugin-registry/catalog-view";

/** 📥️ Reads the caller's checked projection for a Norms browser build. */
export function readNormsBuildCatalogV1(path: string | undefined): Readonly<{ projection: GeneratedCatalogProjection; projectionSha256: string }> | null {
  if (path === undefined) return null;
  if (!isAbsolute(path) || statSync(path).size > 2_097_152) throw Error("An absolute bounded Norms catalog input is required");
  const bytes = readFileSync(path);
  if (bytes.byteLength > 2_097_152) throw Error("Norms catalog input exceeds the build bound");
  return { projection: parseGeneratedCatalogProjectionV1(JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes))), projectionSha256: createHash("sha256").update(bytes).digest("hex") };
}

/** 🧾️ Binds one scoped bundle to the held catalog and its exact serialized projection. */
export function normsBuildStampV1(input: ReturnType<typeof readNormsBuildCatalogV1>, sourceCutDigest: string | undefined, catalogOutputsDigest: string | undefined, browserOutputsDigest: string | undefined) {
  if (!input) {
    if (sourceCutDigest !== undefined || catalogOutputsDigest !== undefined || browserOutputsDigest !== undefined) throw Error("Scoped Norms catalog input is required for release identity");
    return null;
  }
  const exact = (digest: string | undefined): digest is string => digest !== undefined && /^[a-f0-9]{64}$/u.test(digest);
  if (!exact(sourceCutDigest) || !exact(catalogOutputsDigest) || !exact(browserOutputsDigest)) throw Error("Exact Norms release digests are required");
  return { version: 1 as const, sourceCutDigest, catalogOutputsDigest, browserOutputsDigest, projectionSha256: input.projectionSha256 };
}
