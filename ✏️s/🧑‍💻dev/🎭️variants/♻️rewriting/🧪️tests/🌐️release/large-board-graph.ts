import fixture from "./large-board-graph.json";

export function largeBoardGraphMl(): string {
  const nodeId = (index: number) => "n" + String(index).padStart(3, "0");
  const edgeId = (index: number) => "e" + String(index).padStart(3, "0");
  const ports = Array.from({ length: fixture.portsPerDirection }, (_, index) =>
    '<port name="i' + index + '"><data key="direction">in</data></port>' +
    '<port name="o' + index + '"><data key="direction">out</data></port>',
  ).join("");
  const nodes = Array.from({ length: fixture.nodes }, (_, index) => {
    const x = (index % fixture.columns) * fixture.xSpacing;
    const y = Math.floor(index / fixture.columns) * fixture.ySpacing;
    return '<node id="' + nodeId(index) + '"><data key="node-kind">Piece</data><data key="x">' + x + '</data><data key="y">' + y + '</data>' + ports + '</node>';
  });
  const edge = (id: string, a: number, b: number, label = "") =>
    '<edge id="' + id + '" source="' + nodeId(a) + '" target="' + nodeId(b) + '" sourceport="o0" targetport="i0"><data key="edge-kind">Connection</data>' +
    (label ? '<data key="edge-label">' + label + '</data>' : "") + '</edge>';
  const last = fixture.nodes - 1;
  const edges = Array.from({ length: fixture.nodes }, (_, index) => edge(edgeId(index), index, (index + 1) % fixture.nodes));
  edges.push(edge(fixture.parallelId, last, 0, "Closing parallel"), edge(fixture.loopId, last, last, "Closing self-loop"));
  return [
    '<?xml version="1.0" encoding="utf-8"?>',
    '<graphml xmlns="http://graphml.graphdrawing.org/xmlns">',
    '<key id="x" for="node" attr.name="x" attr.type="double"/>',
    '<key id="y" for="node" attr.name="y" attr.type="double"/>',
    '<key id="node-kind" for="node" attr.name="kind" attr.type="string"/>',
    '<key id="edge-kind" for="edge" attr.name="kind" attr.type="string"/>',
    '<key id="edge-label" for="edge" attr.name="label" attr.type="string"/>',
    '<key id="direction" for="port" attr.name="direction" attr.type="string"/>',
    '<graph edgedefault="directed">',
    ...nodes,
    ...edges,
    '</graph>',
    '</graphml>',
  ].join("\n");
}
