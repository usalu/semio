import assert from "node:assert/strict";
export function number(value: any): number {
  if (typeof value === "number") return value;
  assert.match(value?.bits ?? "", /^[0-9a-f]{16}$/i);
  const bytes = Buffer.from(value.bits, "hex");
  return bytes.readDoubleBE();
}
export function assertPlaced(kindId: string, catalog: any, snapshot: any) {
  const expected = catalog.nodeKinds.find((row: any) => row.id === kindId);
  assert.ok(expected);
  const nodes = snapshot.nodes.filter((row: any) => row.nodeKind === kindId);
  assert.equal(nodes.length, 1);
  const node = nodes[0], presentation = expected.presentation;
  assert.equal(node.shape, "rectangle");
  assert.equal(number(node.width), 73);
  assert.equal(number(node.height), 41);
  assert.equal(node.shape, presentation.shape);
  assert.equal(number(node.width), number(presentation.width));
  assert.equal(number(node.height), number(presentation.height));
  assert.equal(node.handles.length, presentation.handles.length);
  assert.ok(node.handles.length > 0);
  for (let i = 0; i < node.handles.length; i++) {
    assert.equal(node.handles[i].handleKind, presentation.handles[i].handleKind);
    assert.equal(number(node.handles[i].angle), number(presentation.handles[i].angle));
    assert.equal(number(node.handles[i].radius), number(presentation.handles[i].radius));
  }
  return node;
}
