import { expect, test } from "bun:test";
import { resolve } from "node:path";

const standards = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards");
for (const [edition, source, owner] of [
 ["IFC4", "4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts", "Ifc4NameOwner"],
 ["IFC2X3", "🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts", "Ifc2x3NameOwner"],
]) test(`${edition} exposes a private label transaction owner`, async () => {
 const module = await import(resolve(standards, source!));
 expect(typeof module[owner!].prototype.setPrivateLabel).toBe("function");
});
