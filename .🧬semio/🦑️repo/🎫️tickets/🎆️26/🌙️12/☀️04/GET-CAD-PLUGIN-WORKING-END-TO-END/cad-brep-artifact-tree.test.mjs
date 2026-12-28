import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { BufferGeometry, Float32BufferAttribute, Object3D } from "three";
import fixture from "../../../../../../../✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/topology.json";

const digest = value => createHash("sha256").update(value).digest("hex");

test("independent Three geometry reproduces component source and tessellation group indices", () => {
  const mesh = new BufferGeometry().setAttribute("position", new Float32BufferAttribute(fixture.positions, 3));
  const floats = Array.from(mesh.getAttribute("position").array);
  const bytes = Buffer.alloc(floats.length * 4);
  floats.forEach((value, i) => bytes.writeFloatLE(value, i * 4));
  const labels = Object.values(fixture.labels).flatMap(labels => labels.map(label => Buffer.from(label + "\0")));
  expect(digest(fixture.handle)).toBe(fixture.expect.handleHash);
  expect(digest(Buffer.concat([bytes, ...labels]))).toBe(fixture.expect.revisionHash);
  for (const [kind, indices] of Object.entries(fixture.expect.picks)) {
    for (const [id, ordinal] of Object.entries(indices)) {
      expect(fixture.labels[kind].indexOf(id)).toBe(ordinal);
      expect(fixture.labels[kind].lastIndexOf(id)).toBe(ordinal);
    }
  }
  mesh.dispose();
});

test("independent Three hierarchy preserves repeated oriented edge uses and canonical inventories", () => {
  const b = fixture.entities;
  const [solid, shell, face, loop, edge, vertex] = [
    b.solids[0][0], b.solids[0][1][0][0], b.shells[0][1][0][0], b.faces[0][1], b.loops[0][1][0][0], b.edges[0][1],
  ];
  const entity = (name, parent) => {
    const node = new Object3D();
    node.name = name;
    parent?.add(node);
    return node;
  };
  const root = entity("B-rep");
  const groups = Object.entries(b).map(([group, list]) => {
    const parent = entity(group, root);
    for (const entry of list) entity(Array.isArray(entry) ? entry[0] : entry, parent);
    return parent;
  });
  expect(groups.map(group => group.name)).toEqual(fixture.expect.groups);
  const lineage = [
    ["Solid", solid], ["Shell", shell], ["Face", face], ["Loop", loop], ["Edge", edge], ["Vertex", vertex],
  ].map(([kind, id]) => kind + " " + id);
  const nested = entity(lineage[0]);
  lineage.slice(1).reduce((parent, name) => entity(name, parent), nested);
  const names = [];
  nested.traverse(node => names.push(node.name));
  expect(names).toEqual(fixture.expect.nested);
  const occurrences = entity("Loop edge uses");
  for (const [id, forward] of b.loops[0][1]) entity(forward ? "Forward" : "Reversed", occurrences).userData.target = id;
  expect(occurrences.children.map(row => row.name)).toEqual(fixture.expect.uses);
  expect(new Set(occurrences.children.map(row => row.userData.target))).toEqual(new Set([edge]));
  expect(occurrences.children[0].uuid).not.toBe(occurrences.children[1].uuid);
});
