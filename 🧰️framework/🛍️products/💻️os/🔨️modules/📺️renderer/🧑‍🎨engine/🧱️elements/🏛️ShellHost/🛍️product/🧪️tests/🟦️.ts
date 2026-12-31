/** 🛍️ Laws of the distribution declaration on the neutral cases, checked against its schema by the repo's own validator. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import Ajv from "ajv";
import { describe, expect, it } from "vitest";
import { productAcceptV1, productDropV1, productImportsV1, productOffersProjectionV1, productTabsV1, productTopStripsV1, WHOLE_SHELL_PRODUCT_V1, type ShellProductV1 } from "../🟦️.ts";

const read = (...path: string[]) => JSON.parse(readFileSync(resolve(import.meta.dirname, ...path), "utf8"));
const cases = read("cases.json") as { product: ShellProductV1; tabs: { id: string; order: number; children?: { id: string; order: number }[] }[]; shown: string[]; nested: string[]; dropped: string[]; groups: [string, string[]][]; rest: string[] };

describe("🛍️ the shell offers what its distribution declares", () => {
  it("accepts the cases and the Remodel declaration by the schema", () => {
    const valid = new Ajv().compile(read("..", "🧬️schema", "🔣️.json"));
    for (const product of [cases.product, read("../../../../../../../../../../✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🛍️product/🔣️.json")]) expect(valid(product), JSON.stringify(valid.errors)).toBe(true);
  });
  it("leaves out hidden tabs at every depth and puts the declared ones first", () => {
    const shown = productTabsV1(cases.product, cases.tabs);
    expect(shown.map((tab) => tab.id)).toEqual(cases.shown);
    expect(shown.find((tab) => tab.id === "more")!.children!.map((tab) => tab.id)).toEqual(cases.nested);
    expect(productTabsV1(WHOLE_SHELL_PRODUCT_V1, cases.tabs)).toBe(cases.tabs);
  });
  it("sends each dropped file to the verb that takes its kind", () => {
    const { groups, rest } = productImportsV1(cases.product, cases.dropped.map((name) => ({ name })));
    expect(groups.map((group) => [group.action, group.files.map((file) => file.name)])).toEqual(cases.groups);
    expect(rest.map((file) => file.name)).toEqual(cases.rest);
  });
  it("narrows only the pickers it declares", () => {
    expect([productAcceptV1(cases.product, "importPayload", ".png,.bin"), productAcceptV1(cases.product, "other", ".bin")]).toEqual([".png", ".bin"]);
  });
  it("joins the two top strips only where declared", () => {
    expect(productTopStripsV1(cases.product, ["a"], ["b"])).toEqual({ start: ["a", "b"], end: [] });
    expect(productTopStripsV1(WHOLE_SHELL_PRODUCT_V1, ["a"], ["b"])).toEqual({ start: ["a"], end: ["b"] });
  });
  it("offers only the declared projections", () => {
    expect(["top", "cabinet"].map((id) => productOffersProjectionV1(cases.product, id))).toEqual([true, false]);
    expect(productOffersProjectionV1(WHOLE_SHELL_PRODUCT_V1, "cabinet")).toBe(true);
  });
  it("runs each import verb on its files, withdraws a refused offer and opens the rest", async () => {
    const calls: string[] = [];
    const ports = {
      offer: (files: { name: string }[]) => (calls.push(`offer ${files.map((file) => file.name).join(" ")}`), () => void calls.push("withdraw")),
      run: async (action: string) => (calls.push(action), { kind: action === "importModel" ? "refused" : "settled" }),
      open: async (file: { name: string }) => void calls.push(`open ${file.name}`),
    };
    await productDropV1(cases.product, cases.dropped.map((name) => ({ name })), ports);
    expect(calls).toEqual(["offer A.PNG b.png", "importFrames", "offer model.glb", "importModel", "withdraw", "open notes.txt"]);
    expect(productDropV1(cases.product, [{ name: "notes.txt" }], ports)).toBeUndefined();
  });
});
