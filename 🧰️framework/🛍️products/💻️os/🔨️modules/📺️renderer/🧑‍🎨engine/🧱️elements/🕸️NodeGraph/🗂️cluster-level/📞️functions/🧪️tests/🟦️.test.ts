/** 🧪️ The functions of a document against the shared case; the set of functions is found a second time with graphlib. */

import { Graph } from "graphlib";
import { describe, expect, it } from "vitest";
import fixture from "./🧫️fixtures/🔣️.json";
import { documentFunctions } from "../../🟦️.ts";
import { functionSections, openedPath, requestedLevel } from "../🟦️.ts";

const snapshot = JSON.stringify({ widgets: fixture.widgets });
const found = documentFunctions(snapshot);
type Row = { readonly id: string; readonly kind: string; readonly tree?: { readonly neurons: readonly Row[] } };

describe("functions", () => {
  it("lists every cluster at any depth with its contract", () => {
    expect(found.map((entry) => ({ ...entry, inputs: entry.inputs.map((port) => `${port.id}:${port.name}`), outputs: entry.outputs.map((port) => `${port.id}:${port.name}`) }))).toEqual(fixture.functions);
    const graph = new Graph();
    const visit = (row: Row, parent: string) => {
      if (!row.tree) return;
      graph.setEdge(parent, row.id);
      row.tree.neurons.forEach((inner) => visit(inner, row.id));
    };
    (fixture.widgets as unknown as Row[]).forEach((widget) => visit(widget, "document"));
    expect(graph.nodes().filter((id) => id !== "document").sort()).toEqual(found.map((entry) => entry.id).sort());
  });

  it.each(fixture.opened)("$name", ({ path, node, to }) => {
    expect(openedPath(found, snapshot, path, node)).toEqual(to);
  });

  it.each(["en", "de"] as const)("offers one call row per function in %s", (language) => {
    const [section] = functionSections(found, language);
    expect([section!.title, section!.items![0]!.summary]).toEqual([fixture.sections[language].title, fixture.sections[language].summary]);
    expect(section!.items!.map((item) => [item.kind, item.neuronKind])).toEqual(found.map((entry) => ["call", entry.id]));
    expect(functionSections([], language)).toEqual([]);
  });

  it.each(fixture.requests)("$name", ({ capabilities, path }) => {
    expect(requestedLevel(capabilities)).toEqual(path && JSON.stringify(path));
    expect((JSON.parse(capabilities) as { openLevel?: unknown[] }).openLevel?.every((id) => typeof id === "string") ? (JSON.parse(capabilities) as { openLevel: string[] }).openLevel : null).toEqual(path);
  });
});
