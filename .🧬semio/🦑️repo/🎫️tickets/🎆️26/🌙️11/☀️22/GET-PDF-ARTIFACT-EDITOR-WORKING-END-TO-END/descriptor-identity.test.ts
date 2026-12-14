import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { verifyBrowserFactoryDescriptorV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";

const root = "✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/🧩️component";
const json = JSON.parse(readFileSync(root + "/🔣️.json", "utf8"));
const pack = readFileSync(root + "/🛂️.descriptor.semio");
const encode = (value: unknown) => new TextEncoder().encode(JSON.stringify(value));
const reorder = (value: any): any => Array.isArray(value) ? value.map(reorder) : value && typeof value === "object" ? Object.fromEntries(Object.entries(value).reverse().map(([key, item]) => [key, reorder(item)])) : value;
const cases = JSON.parse(readFileSync(new URL("./descriptor-identity-cases.json", import.meta.url), "utf8"));

test("factory descriptor preserves model semantics and exact pack", () => {
  for (const row of cases) {
    const candidate = structuredClone(json);
    if (row.operation === "mutate") candidate.packageId = "semio:foreign";
    const text = encode(row.operation === "reorder" ? reorder(candidate) : candidate);
    const candidatePack = Uint8Array.from(pack);
    if (row.operation === "pack") candidatePack[candidatePack.length - 1] ^= 1;
    const run = () => verifyBrowserFactoryDescriptorV1(text, pack, candidatePack);
    if (row.accept) expect(run).not.toThrow(); else expect(run).toThrow();
  }
});
