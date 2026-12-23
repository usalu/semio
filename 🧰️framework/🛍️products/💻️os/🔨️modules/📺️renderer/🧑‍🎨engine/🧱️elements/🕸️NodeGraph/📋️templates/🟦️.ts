/** 🧩️ The ready-made graphs installed extensions declare: how they appear in the palette and the edit row that lays one down.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}. The data rides the app catalogue; inserting is one paste row, so it is one undo step with fresh ids.
 */

import { type AppCatalogue, type AppCatalogueTemplate } from "@semio-tech/framework";
import { catalogueText, catalogueTranslations } from "../🧩️extension-texts/🟦️.ts";
import type { FlowCatalogueSection } from "../🪄️catalogue-spotlight/🟦️.tsx";

export const TEMPLATE_ITEM_KIND = "flowTemplate";
const COLUMN = 220;
const ROW = 120;

type Tree = {
  readonly neurons?: readonly { readonly id: string; readonly kind: string; readonly params?: { readonly [key: string]: unknown }; readonly tree?: unknown }[];
  readonly synapses?: readonly { readonly id: string; readonly from: string; readonly to: string; readonly fromPort?: string; readonly toPort?: string }[];
};

/** 📋️ The clipboard fragment of a template: sources left, every node one column right of its furthest source. `null` when the tree holds nothing this can lay down. */
export function templateFragment(treeJson: string): string | null {
  let tree: Tree;
  try {
    tree = JSON.parse(treeJson) as Tree;
  } catch {
    return null;
  }
  const neurons = tree.neurons ?? [];
  if (neurons.length === 0) return null;
  const column = new Map(neurons.map((neuron) => [neuron.id, 0]));
  const synapses = (tree.synapses ?? []).filter((wire) => column.has(wire.from) && column.has(wire.to));
  for (let pass = 0; pass < neurons.length; pass += 1) {
    let moved = false;
    for (const wire of synapses) {
      const next = (column.get(wire.from) ?? 0) + 1;
      if (next < neurons.length && next > column.get(wire.to)!) {
        column.set(wire.to, next);
        moved = true;
      }
    }
    if (!moved) break;
  }
  const rows = new Map<number, number>();
  const nodes = neurons.map((neuron) => {
    const x = column.get(neuron.id)!;
    const y = rows.get(x) ?? 0;
    rows.set(x, y + 1);
    const position = { x: x * COLUMN, y: y * ROW };
    if (neuron.tree) {
      const name = typeof neuron.params?.name === "string" ? neuron.params.name : "";
      const held = [{ key: "name", value: name }, { key: "tree", value: JSON.stringify(neuron.tree) }, { key: "params", value: JSON.stringify(neuron.params ?? {}) }];
      return { id: neuron.id, kind: "cluster", label: name, params: held, position };
    }
    const params = [
      { key: "neuronKind", value: neuron.kind },
      { key: "params", value: JSON.stringify(neuron.params ?? {}) },
      { key: "inputPorts", value: "[]" },
      { key: "outputPorts", value: "[]" },
      { key: "preview", value: "true" },
    ];
    return { id: neuron.id, kind: "neuron", label: "neuron", params, position };
  });
  const edges = synapses.map((wire) => ({ id: wire.id, from: { node: wire.from, port: wire.fromPort ?? "" }, to: { node: wire.to, port: wire.toPort ?? "" }, kind: "data" }));
  return JSON.stringify({ schema: "s.flow.clipboard", nodes, edges });
}

export function catalogueTemplates(catalogue: AppCatalogue | undefined): readonly AppCatalogueTemplate[] {
  return (catalogue?.extensions ?? []).flatMap((extension) => extension.templates ?? []);
}

/** 🗂️ The palette section of the installed templates that carry a name in both languages; `null` when there is none. */
export function templateSection(catalogue: AppCatalogue | undefined, language: string, title: string): FlowCatalogueSection | null {
  const translations = catalogueTranslations(catalogue);
  const items = catalogueTemplates(catalogue).flatMap((template) => {
    const translation = translations.get(template.id);
    if (!translation?.name || templateFragment(template.treeJson) === null) return [];
    return [{ kind: TEMPLATE_ITEM_KIND, action: template.id, name: catalogueText(translation.name, language), abbreviation: "", icon: "emoji:🧩️", summary: translation.summary ? catalogueText(translation.summary, language) : "" }];
  });
  return items.length === 0 ? null : { id: "templates", title, items };
}

/** ➕️ The row that lays the template `id` down with its top left node at `at`. */
export function templateOperation(catalogue: AppCatalogue | undefined, id: string, at: { readonly x: number; readonly y: number }) {
  const template = catalogueTemplates(catalogue).find((candidate) => candidate.id === id);
  const text = template ? templateFragment(template.treeJson) : null;
  return text === null ? null : { operation: "paste", text, x: at.x, y: at.y };
}
