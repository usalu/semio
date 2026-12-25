import { isAbsolute, join, resolve } from "node:path";
import { validateJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { holdOwnedRunSourceV1 } from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🎯️run-source/🟦️.ts";

export type SourceCutProductIdentityV1 = Readonly<{ version: 1; sourceDigest: string }>;

/** 📸️ Projects source-cut product DATA beneath the mounted product root; it does not issue custody. */
export function sourceCutProductsRootV1(productsRoot: string, value: unknown): string {
  if (!isAbsolute(productsRoot) || resolve(productsRoot) !== productsRoot || validateJsonSchemaSubset(schema, value).length) throw Error("Canonical products root and exact source cut required");
  const path = join(productsRoot, "c", (value as { sourceDigest: string }).sourceDigest);
  if (path.length > 176) throw Error("Bounded source-cut products root required");
  return path;
}

/** 🧷️ The product root that a producer publishes under and its consumers read: that of the snapshot the run owns, else `productsRoot` itself.
 * @see ../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🎯️run-source/🟦️.ts */
export async function ownedSourceProductsRootV1(productsRoot: string, workspace: string, environment: Readonly<Record<string, string | undefined>> = process.env): Promise<string> {
  const owned = await holdOwnedRunSourceV1(environment, workspace);
  return owned ? sourceCutProductsRootV1(productsRoot, { version: 1, sourceDigest: owned.digest }) : productsRoot;
}
