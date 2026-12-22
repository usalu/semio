import { expect, test } from "bun:test";

const windows = "../../../../../../../✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows";

test("the three window config parsers require and keep the hide and isolate lists", async () => {
  for (const [folder, name] of [["🧊️world", "BimWorldWindowConfig"], ["🗺️plan", "BimPlanWindowConfig"], ["📐️section", "BimSectionWindowConfig"]] as const) {
    const module = await import(`${windows}/${folder}/🎚️config/🧬️schema/🟦️.ts`);
    const schema = (await import(`${windows}/${folder}/🎚️config/🧬️schema/🔣️.json`)).default;
    const sample = Object.fromEntries(schema.required.map((key: string) => [key, value(schema, schema.properties[key])]));
    sample.hiddenElements = ["w-east"];
    sample.isolatedElements = ["w-south"];
    const parsed = module[`parse${name}`](sample);
    expect(Object.keys(parsed).sort()).toEqual([...schema.required].sort());
    expect([parsed.hiddenElements, parsed.isolatedElements]).toEqual([["w-east"], ["w-south"]]);
  }
});

function value(root: any, shape: any): unknown {
  if (shape.$ref?.endsWith("viewport/2d")) return { x: 0, y: 0, zoom: 40 };
  if (shape.$ref?.endsWith("viewport/3d")) return { position: [1, 1, 1], target: [0, 0, 0], zoom: 1 };
  if (shape.$ref) return value(root, root.$defs[shape.$ref.split("/").at(-1)]);
  if (shape.type === "object") return Object.fromEntries(shape.required.map((key: string) => [key, value(root, shape.properties[key])]));
  if (shape.type === "array") return [value(root, shape.items)];
  return { string: "a", number: 1, boolean: false }[shape.type as string];
}
