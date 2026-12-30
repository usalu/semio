import { validateJsonSchemaSubset } from "../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

export type NormsReleaseRequestV1 = Readonly<{ stage: "build-release-components" | "verify-release-catalog" | "bundle-release" | "assemble-release"; sourceCutDigest?: string }>;

/** 🎯️ Selects only the authored release stages and their exact retained source digest. */
export function normsReleaseRequestV1(args: readonly string[]): NormsReleaseRequestV1 | undefined {
  if (args.length < 1 || args.length > 2) return undefined;
  const value = { stage: args[0], ...(args[1] === undefined ? {} : { sourceCutDigest: args[1] }) };
  if (validateJsonSchemaSubset(schema, value).length || value.stage !== "build-release-components" && value.sourceCutDigest === undefined) return undefined;
  return Object.freeze(value as NormsReleaseRequestV1);
}
