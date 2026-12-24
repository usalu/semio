// 🔮️ Independent Three.js oracle for the outline fixture: replays every step on an Object3D scene graph and compares the trees.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Group, Object3D, Scene } from "three";

const fixture = JSON.parse(readFileSync(new URL("./🔣️.json", import.meta.url), "utf8"));
const scene = new Scene();
const groups = [];
let order = [];
for (const name of fixture.objects) {
  const object = Object.assign(new Object3D(), { name });
  scene.add(object);
  order.push(object);
}

const named = (name) => scene.getObjectByName(name);
const meshes = (node) => (node.isGroup ? node.children.flatMap(meshes) : [node]);

function insert(parent, index, ...nodes) {
  for (const node of nodes) node.removeFromParent();
  for (const node of nodes) parent.add(node);
  parent.children.splice(parent.children.length - nodes.length, nodes.length);
  parent.children.splice(index, 0, ...nodes);
}

function outline(node) {
  if (!node.isGroup) return node.name;
  return { [node.name]: node.children.map(outline) };
}

function printed() {
  return [...groups.filter((group) => group.parent === scene), ...order.filter((object) => object.parent === scene)].map(outline);
}

const apply = {
  group({ select }) {
    const selected = new Set(select.map(named));
    const items = [];
    for (const object of order.filter((object) => selected.has(object))) {
      let item = object;
      while (item.parent !== scene && meshes(item.parent).every((mesh) => selected.has(mesh))) item = item.parent;
      if (!items.includes(item)) items.push(item);
    }
    const group = Object.assign(new Group(), { name: `Group ${groups.length + 1}` });
    const parent = items.every((item) => item.parent === items[0].parent) ? items[0].parent : scene;
    const at = Math.min(...items.map((item) => parent.children.indexOf(item)));
    for (const item of items) group.add(item);
    insert(parent, at, group);
    groups.push(group);
  },
  move({ item, target, position }) {
    const node = named(item);
    const onto = named(target);
    node.removeFromParent();
    if (position === "inside") onto.add(node);
    else insert(onto.parent, onto.parent.children.indexOf(onto) + (position === "after" ? 1 : 0), node);
  },
  ungroup({ group }) {
    const node = named(group);
    insert(node.parent, node.parent.children.indexOf(node), ...node.children);
    node.removeFromParent();
    groups.splice(groups.indexOf(node), 1);
  },
  delete({ select }) {
    for (const name of select) {
      const node = named(name);
      node.removeFromParent();
      order = order.filter((object) => object !== node);
    }
  },
  duplicate({ item, as }) {
    const source = named(item);
    const copy = Object.assign(new Object3D(), { name: as });
    insert(source.parent, source.parent.children.indexOf(source) + 1, copy);
    order.splice(order.indexOf(source) + 1, 0, copy);
  },
};

for (const [index, step] of fixture.steps.entries()) {
  apply[step.do](step);
  assert.deepStrictEqual(printed(), step.outline, `step ${index} (${step.do})`);
}
console.log(`outline oracle: ${fixture.steps.length} steps agree`);
