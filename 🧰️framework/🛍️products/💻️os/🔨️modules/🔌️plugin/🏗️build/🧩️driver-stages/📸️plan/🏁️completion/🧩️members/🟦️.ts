import { createHash } from "node:crypto";
import { validateJsonSchemaSubset } from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

export type BrowserComponentDeclarationV1 = Readonly<{ component: string; package: string; cratePath: string }>;
export type BrowserComponentMemberV1 = BrowserComponentDeclarationV1 & Readonly<{
  modelGeneration: string;
  componentReceiptSha256: string;
  transpileReceiptSha256: string;
}>;
export type BrowserComponentGroupV1 = Readonly<{
  version: 1;
  sourceCutDigest: string;
  plugin: string;
  profile: "prototype" | "release";
  descriptorSha256: string;
  browserReceiptSha256: string;
  members: readonly BrowserComponentMemberV1[];
}>;

const distinct = (rows: readonly string[]) => new Set(rows).size === rows.length;
const canonicalPath = (path: string) => !path.includes("\\") && !path.includes(":") && path.split("/").every(part => part !== "" && part !== "." && part !== "..");

/** 🧾️ Binds a browser publication to its complete declared factory roster and their separate producer receipts.
 * @see ./🧬️schema/🔣️.json */
export function requireBrowserComponentGroupV1(value: unknown, expected: Omit<BrowserComponentGroupV1, "version" | "members">, declarations: readonly BrowserComponentDeclarationV1[]): BrowserComponentGroupV1 {
  if (validateJsonSchemaSubset(schema, value).length) throw Error("Closed browser component group required");
  const group = value as BrowserComponentGroupV1;
  if (group.sourceCutDigest !== expected.sourceCutDigest || group.plugin !== expected.plugin || group.profile !== expected.profile || group.descriptorSha256 !== expected.descriptorSha256 || group.browserReceiptSha256 !== expected.browserReceiptSha256) throw Error("Browser component group differs from its owned publication");
  if (group.members.length !== declarations.length || !distinct(group.members.map(row => row.component)) || !distinct(group.members.map(row => row.package)) || !distinct(group.members.map(row => row.cratePath)) || !distinct(group.members.map(row => row.package.replaceAll("-", "_")))) throw Error("Distinct exact browser component roster required");
  for (const [index, member] of group.members.entries()) {
    const declaration = declarations[index];
    if (!declaration || !canonicalPath(member.cratePath) || member.component !== declaration.component || member.package !== declaration.package || member.cratePath !== declaration.cratePath) throw Error("Browser component declaration differs from its prepared roster");
  }
  return group;
}

/** 🌉️ Chooses the actual factory names in the declared component order. */
export function browserComponentFactoriesV1(group: Pick<BrowserComponentGroupV1, "members">): Readonly<Record<string, string>> {
  return Object.freeze(Object.fromEntries(group.members.map(row => [row.component, row.package.replaceAll("-", "_")])));
}

/** 🔏️ Fingerprints the ordered verified model and transpile evidence for the module byte receipt. */
export function browserComponentProvenanceV1(group: Pick<BrowserComponentGroupV1, "sourceCutDigest" | "plugin" | "profile" | "descriptorSha256" | "members">): string {
  const members = group.members.map(member => [member.component, member.package, member.cratePath, member.modelGeneration, member.componentReceiptSha256, member.transpileReceiptSha256]);
  return createHash("sha256").update(JSON.stringify([1, group.sourceCutDigest, group.plugin, group.profile, group.descriptorSha256, members])).digest("hex");
}
