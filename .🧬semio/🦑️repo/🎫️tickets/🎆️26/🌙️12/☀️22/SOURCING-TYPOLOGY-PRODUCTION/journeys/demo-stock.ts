import { readFileSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";

/** 📦️ The demo stock and the module reuse rows as the journeys expect them: ids, names, typology and availability from the language-agnostic `📦️expected-stock.json`, every German text and tree label from the shipped definitions; `SOURCING_TREE` names the tree the site under test was built from. */

export type Language = "en" | "de";
export type Text = { en: string; de: string };
export type TypologyNode = { id: string; label: Text; children?: TypologyNode[] };
export type Row = { id: string; module: string; typology: string[]; en: string; de: string; availability: number };

export const repository = resolve(import.meta.dir, "../../../../../../../..");
export const sourcing = join(process.env.SOURCING_TREE ?? repository, "✏️s/🔌️plugins/🪵️sourcing");
const subset = join(sourcing, "🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any");
const json = (path: string) => JSON.parse(readFileSync(path, "utf8"));

export const definitions = new Map<string, any>(readdirSync(join(sourcing, "🧩️extensions")).map(folder => json(join(sourcing, "🧩️extensions", folder, "🧬️typology/🔣️.json"))).map(definition => [definition.id, definition]));
const expected = json(join(subset, "🧪️tests/🧫️fixtures/📦️expected-stock.json")) as { id: string; name: string; moduleId: string; typologyPath: string[]; availability: number }[];
export const stock: Row[] = expected.map(kind => {
  const preset = definitions.get(kind.moduleId).presets.find((candidate: { id: string }) => `${kind.moduleId}-${candidate.id}` === kind.id);
  return { id: kind.id, module: kind.moduleId, typology: kind.typologyPath, en: kind.name, de: preset.label.de, availability: kind.availability };
});
const forest = (side: string, english: string, german: string): Row => ({ id: `hexagonal-cut-concrete-forest-${side}`, module: "reuse", typology: ["reuse", "concrete", "forest"], en: `Hexagonal Cut Concrete Forest ${english}`, de: `Sechseckig geschnittener Betonwald ${german}`, availability: 12 });
export const reuseStock: Row[] = [forest("left", "Left", "links"), forest("right", "Right", "rechts")];
const reuseTree: TypologyNode = { id: "reuse", label: { en: "Reuse", de: "Wiederverwendung" }, children: [{ id: "concrete", label: { en: "Concrete", de: "Beton" }, children: [{ id: "forest", label: { en: "Forest", de: "Wald" } }] }] };

/** 📚️ The object kinds the catalogue offers, one per shipped preset plus the reuse rows: what a restock leaves in the pool. */
export const catalogueSize = [...definitions.values()].reduce((sum, definition) => sum + definition.presets.length, 0) + reuseStock.length;

export const trees = new Map<string, TypologyNode>([...[...definitions.values()].map(definition => [definition.id, { id: definition.id, label: definition.label, children: definition.variants }] as const), ["reuse", reuseTree]]);
export const moduleLabel = (module: string, language: Language) => trees.get(module)!.label[language];
export function pathLabels(path: string[], language: Language): string[] {
  let nodes: TypologyNode[] = [...trees.values()];
  return path.map(segment => {
    const node = nodes.find(candidate => candidate.id === segment);
    nodes = node?.children ?? [];
    return node?.label[language] ?? segment;
  });
}
export const flatten = (node: TypologyNode, prefix: string[] = []): string[][] => [[...prefix, node.id], ...(node.children ?? []).flatMap(child => flatten(child, [...prefix, node.id]))];
export const byId = (id: string) => [...stock, ...reuseStock].find(row => row.id === id)!;
