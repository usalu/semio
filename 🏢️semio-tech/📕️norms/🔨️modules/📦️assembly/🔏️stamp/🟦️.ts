import { createHash } from "node:crypto";
import { compileJsonSchemaSubset } from "../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../../../🧬️schema/🔣️.json" with { type: "json" };

export const NORMS_RELEASE_STAMP_FILE = "🔣️norms-release.json";
export const NORMS_NPM_NOTICES_FILE = "🔣️norms-npm-notices.json";
export const NORMS_BROWSER_RELEASE_META = "semio-norms-browser-release";
const validateStamp = compileJsonSchemaSubset(schema.definitions.ReleaseStamp);

/** 🔏️ Binds the staged Vite output to the same component cut and exact catalog projection that assembly holds. */
export function requireNormsReleaseStampV1(value: unknown, catalog: Readonly<{ sourceCutDigest: string; catalogOutputsDigest: string; browserOutputsDigest: string; projection: unknown }>): void {
  if (validateStamp.validate(value).length) throw Error("A complete Norms bundle release stamp is required");
  const stamp = value as { sourceCutDigest: string; catalogOutputsDigest: string; browserOutputsDigest: string; projectionSha256: string };
  const projectionSha256 = createHash("sha256").update(`${JSON.stringify(catalog.projection)}\n`).digest("hex");
  if (stamp.sourceCutDigest !== catalog.sourceCutDigest || stamp.catalogOutputsDigest !== catalog.catalogOutputsDigest || stamp.projectionSha256 !== projectionSha256) throw Error("The Norms bundle was built from a different catalog or source cut");
  if (stamp.browserOutputsDigest !== catalog.browserOutputsDigest) throw Error("The Norms bundle was built from different browser artifacts");
}
