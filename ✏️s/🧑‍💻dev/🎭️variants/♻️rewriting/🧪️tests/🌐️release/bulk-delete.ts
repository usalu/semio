import fixture from "./bulk-delete.json";

export const bulkDeleteEdgeIds = () => Array.from({ length: fixture.edgeCount }, (_, index) => fixture.edgePrefix + String(index).padStart(fixture.edgeDigits, "0"));
export const bulkDeleteGraphMl = () => [
  '<?xml version="1.0" encoding="utf-8"?>',
  '<graphml xmlns="http://graphml.graphdrawing.org/xmlns">',
  '<key id="x" for="node" attr.name="x" attr.type="double"/>',
  '<key id="y" for="node" attr.name="y" attr.type="double"/>',
  '<key id="node-kind" for="node" attr.name="kind" attr.type="string"/>',
  '<key id="edge-kind" for="edge" attr.name="kind" attr.type="string"/>',
  '<graph edgedefault="directed">',
  ...[["a", -150], ["b", 150], ["keep", 900]].map(([id, x]) => '<node id="' + id + '"><data key="node-kind">Piece</data><data key="x">' + x + '</data><data key="y">0</data></node>'),
  ...bulkDeleteEdgeIds().map(id => '<edge id="' + id + '" source="a" target="b"><data key="edge-kind">Connection</data></edge>'),
  "</graph>", "</graphml>",
].join("\n");
