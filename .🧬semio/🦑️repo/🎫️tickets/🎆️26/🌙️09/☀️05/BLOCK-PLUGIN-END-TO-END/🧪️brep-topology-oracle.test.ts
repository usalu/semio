import { expect, test } from "bun:test";
import { DirectedGraph } from "graphology";
import { resolve } from "node:path";

const fixture = await Bun.file(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧬️schema/📸️snapshot/🧪️tests/🧫️fixtures/🕸️topology-references.json")).json() as { reference: string; target: string }[];

const sources = {
  edgeVertex: ["edge:e1", "vertex:v1"],
  faceOuter: ["face:f1", "loop:l1"],
  faceInner: ["face:f1", "loop:l1"],
  loopEdge: ["loop:l1", "edge:e1"],
  shellFace: ["shell:s1", "face:f1"],
  solidOuter: ["solid:so1", "shell:s1"],
  solidInner: ["solid:so1", "shell:s1"],
  solidAdditionalOuter: ["solid:so1", "shell:s1"],
} as const;

for (const { reference, target } of fixture) {
  test("native topology fixture " + reference + " " + JSON.stringify(target), () => {
    const graph = new DirectedGraph();
    for (const node of new Set(Object.values(sources).flat())) graph.addNode(node);
    if (reference === "valid") {
      for (const [source, destination] of [sources.edgeVertex, sources.faceOuter, sources.loopEdge, sources.shellFace, sources.solidOuter]) {
        graph.addDirectedEdge(source, destination);
      }
      expect(graph.size).toBe(5);
      return;
    }
    if (reference === "untrimmedSphere") {
      for (const [source, destination] of [sources.shellFace, sources.solidOuter]) graph.addDirectedEdge(source, destination);
      expect(graph.outDegree("face:f1")).toBe(0);
      expect(graph.size).toBe(2);
      return;
    }
    const [source, validDestination] = sources[reference as keyof typeof sources];
    const kind = validDestination.split(":")[0];
    const destination = kind + ":" + target;
    expect(graph.hasNode(source)).toBe(true);
    expect(() => graph.addDirectedEdge(source, destination)).toThrow();
  });
}
