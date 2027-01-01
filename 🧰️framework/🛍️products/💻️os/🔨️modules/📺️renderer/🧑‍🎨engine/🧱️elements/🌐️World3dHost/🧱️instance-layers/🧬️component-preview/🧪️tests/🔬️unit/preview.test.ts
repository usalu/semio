/** 🧪️ Checks selected draw buffers against a Three.js transform of the neutral document vertices. */
import { presentComponentSample } from "../../../../🧪️tests/🧩️component/present-component-sample.ts";
import { expect, test } from "bun:test";
import { BufferGeometry, Float32BufferAttribute, Group, InterleavedBuffer, InterleavedBufferAttribute, Mesh, Quaternion, Triangle, Vector3 } from "three";
import { LineSegmentsGeometry } from "three/addons/lines/LineSegmentsGeometry.js";
import { bindWorldComponentVertices, createWorldComponentPreview } from "../../🟦️.ts";
import { geometryFromMesh } from "../../../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { applyGumballLivePreviewDeltaToPose, world3dGumballSelectionArgsV1, worldGumballStep, WORLD_GUMBALL_IDLE } from "../../../../🧮️gumball-math/🟦️.ts";
import { mergeWorldSelectionWithLeftoverV1, worldCommandSelectionV1 } from "../../../../🔗️instance-selection/🟦️.ts";
import rebind from "./component-rebind.json";
import interleaved from "./interleaved-upload.json";
import fixture from "./case.json";
import nested from "./nested-placement.json";
import upload from "./gpu-ranges.json";
import selections from "./selections.json";
import { componentPreviewTargetsV1, createComponentPreviewGroupV1 } from "../../../🤝️component-preview-group/🟦️.ts";

const { positions, vertexIds, selectedIds, edges, placement } = fixture;

test("positions, duplicated corners, edges, shared instances, cancel and absolute updates", () => {
  const mesh = new BufferGeometry();
  mesh.setAttribute("position", new Float32BufferAttribute(positions, 3));
  bindWorldComponentVertices(mesh, vertexIds);
  const a = new Mesh(mesh);
  const b = new Mesh(mesh);
  const edge = new BufferGeometry();
  const edgePoints = edges.flatMap(index => positions.slice(index * 3, index * 3 + 3));
  edge.setAttribute("position", new Float32BufferAttribute(edgePoints, 3));
  bindWorldComponentVertices(edge, edges.map(index => vertexIds[index]!));
  const wideOriginal = new LineSegmentsGeometry().setPositions(edgePoints);
  const wide = new Mesh(wideOriginal);
  wide.userData.worldComponentLineSource = edge;
  const root = new Group();
  root.position.fromArray(placement.position);
  root.quaternion.setFromAxisAngle(new Vector3().fromArray(placement.axis), placement.angle);
  root.scale.fromArray(placement.scale);
  root.add(a, wide);
  root.updateMatrixWorld(true);
  const localPivot = new Vector3().fromArray(fixture.pivot);
  const pivot = root.localToWorld(localPivot.clone()).toArray();
  const preview = createWorldComponentPreview(selectedIds);
  const expected = (map: (point: Vector3) => Vector3) => vertexIds.map((id, index) => {
    const point = new Vector3().fromArray(positions, index * 3);
    return selectedIds.includes(id) ? map(point).toArray() : point.toArray();
  });
  const verify = (wanted: number[][]) => {
    expect(a.geometry).not.toBe(mesh);
    expect(b.geometry).toBe(mesh);
    expect([...mesh.getAttribute("position").array]).toEqual(positions);
    for (const [index, tuple] of wanted.entries()) {
      const actual = new Vector3().fromBufferAttribute(a.geometry.getAttribute("position"), index);
      expect(actual.distanceTo(new Vector3().fromArray(tuple))).toBeLessThan(1e-5);
    }
    for (const [index, vertex] of edges.entries()) {
      const endpoint = wide.geometry.getAttribute(index % 2 === 0 ? "instanceStart" : "instanceEnd");
      const actual = new Vector3().fromBufferAttribute(endpoint, Math.floor(index / 2));
      expect(actual.distanceTo(new Vector3().fromArray(wanted[vertex]!))).toBeLessThan(1e-5);
      expect(wide.geometry.boundingBox!.containsPoint(actual)).toBe(true);
      expect(wide.geometry.boundingSphere!.containsPoint(actual)).toBe(true);
    }
    expect([...root.position.toArray()]).toEqual(placement.position);
    expect([...root.scale.toArray()]).toEqual(placement.scale);
  };

  const [dx, dy, dz] = fixture.translation as [number, number, number];
  presentComponentSample(preview, root, { kind: "translate", dx, dy, dz }, pivot);
  verify(expected(point => root.worldToLocal(root.localToWorld(point).add(new Vector3(dx, dy, dz)))));
  const worldAxis = new Vector3().fromArray(fixture.turn.axis);
  const worldTurn = new Quaternion().setFromAxisAngle(worldAxis, fixture.turn.angle);
  presentComponentSample(preview, root, { kind: "rotate", qx: worldTurn.x, qy: worldTurn.y, qz: worldTurn.z, qw: worldTurn.w }, pivot);
  const worldPivot = new Vector3().fromArray(pivot);
  verify(expected(point => root.worldToLocal(root.localToWorld(point).sub(worldPivot).applyQuaternion(worldTurn).add(worldPivot))));
  const [sx, sy, sz] = fixture.stretch as [number, number, number];
  presentComponentSample(preview, root, { kind: "scale", sx, sy, sz }, pivot);
  verify(expected(point => root.worldToLocal(root.localToWorld(point).sub(worldPivot).multiply(new Vector3(sx, sy, sz)).add(worldPivot))));
  presentComponentSample(preview, root, null, pivot);
  verify(expected(point => point));
  preview.dispose();
  expect(a.geometry).toBe(mesh);
  expect(wide.geometry).toBe(wideOriginal);

  presentComponentSample(preview, root, { kind: "translate", dx, dy, dz }, pivot);
  const authoritative = mesh.clone();
  const overlay = a.geometry;
  let released = false;
  overlay.addEventListener("dispose", () => { released = true; });
  a.geometry = authoritative;
  preview.dispose();
  expect(released).toBe(true);
  expect(a.geometry).toBe(authoritative);
});

test("tessellated positions retain source identities for indexed and corner-attribute geometry", () => {
  const data = {
    positions: [0, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0],
    vertexIds: [16, 5, 23, 11],
    normals: [],
    indices: [1, 2, 0, 0, 2, 3],
  };
  const corners = { ...data, attributes: { uv: { domain: "corner", semantic: "uv", interpolation: "linear", values: [[1, 0], [1, 1], [0, 0], [0, 0], [1, 1], [0, 1]] } } } as const;
  const indexed = geometryFromMesh(data);
  const expanded = geometryFromMesh(corners);
  const a = new Mesh(indexed);
  const b = new Mesh(expanded);
  const root = new Group().add(a, b);
  const preview = createWorldComponentPreview([16]);
  presentComponentSample(preview, root, { kind: "translate", dx: 0, dy: 0, dz: 1.5 }, [0, 0, 0]);
  const heights = (geometry: BufferGeometry) => Array.from({ length: geometry.getAttribute("position").count }, (_, index) => geometry.getAttribute("position").getZ(index));
  expect(heights(a.geometry)).toEqual([1.5, 0, 0, 0]);
  expect(heights(b.geometry)).toEqual([0, 0, 1.5, 1.5, 0, 0]);
  expect(heights(indexed)).toEqual([0, 0, 0, 0]);
  expect(heights(expanded)).toEqual([0, 0, 0, 0, 0, 0]);
  preview.dispose();
  expect(a.geometry).toBe(indexed);
  expect(b.geometry).toBe(expanded);
});

test("an edit updates adjacent normals and retains untouched authored shading", () => {
  const mesh = new BufferGeometry();
  mesh.setAttribute("position", new Float32BufferAttribute([0, 0, 0, 1, 0, 0, 0, 1, 0, 2, 0, 0, 3, 0, 0, 2, 1, 0], 3));
  mesh.setAttribute("normal", new Float32BufferAttribute([0, 0, 1, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 0, 1, 0, 0], 3));
  bindWorldComponentVertices(mesh, [0, 1, 2, 3, 4, 5]);
  const node = new Mesh(mesh);
  const root = new Group().add(node);
  const preview = createWorldComponentPreview([1]);
  presentComponentSample(preview, root, { kind: "translate", dx: 0, dy: 0, dz: 1 }, [0, 0, 0]);
  const expected = new Triangle(new Vector3(), new Vector3(1, 0, 1), new Vector3(0, 1, 0)).getNormal(new Vector3());
  const normals = node.geometry.getAttribute("normal");
  expect("updateRanges" in normals && normals.updateRanges).toEqual(upload.normalRanges);
  expect(new Vector3().fromBufferAttribute(normals, 0).distanceTo(expected)).toBeLessThan(1e-5);
  expect([...normals.array].slice(9)).toEqual([...mesh.getAttribute("normal").array].slice(9));
  presentComponentSample(preview, root, null, [0, 0, 0]);
  expect([...node.geometry.getAttribute("normal").array]).toEqual([...mesh.getAttribute("normal").array]);
  preview.dispose();
});

test("an object-only overlay cannot erase acknowledged component command targets", () => {
  const instanceId = "fixture";
  const before = { position: [0, 0, 0], quaternion: [0, 0, 0, 1], scale: [1, 1, 1] } as const;
  const after = { ...before, position: [0, 1, 0] } as const;
  for (const [mode, component] of [["vertex", 7], ["edge", 3], ["face", 5]] as const) {
    const target = `lowpoly-document.${instanceId}.${mode}.${component}`;
    const confirmed = { selectionMode: mode, gumballSelectionIds: [target], componentTransform: { instanceId, vertexIds: selectedIds }, gumballActive: true };
    const plain = world3dGumballSelectionArgsV1(worldCommandSelectionV1({ ...confirmed, ids: [] }, []));
    const covered = world3dGumballSelectionArgsV1(worldCommandSelectionV1({ ...confirmed, ids: ["unacknowledged"] }, []));
    expect(plain).toEqual({ mode, ids: [target] });
    expect(covered).toEqual(plain);
    const cleared = mergeWorldSelectionWithLeftoverV1(confirmed, { ids: [], hoveredId: null, gumballActive: false, gumballAnchorId: null, selectionCleared: true });
    expect(world3dGumballSelectionArgsV1(cleared).ids).toEqual([]);
    const started = worldGumballStep(WORLD_GUMBALL_IDLE, { kind: "start", handle: "moveY", pose: before, targets: covered, live: false, cumulative: false, transformMode: "move" });
    const commit = worldGumballStep(started.gesture, { kind: "release", handle: "moveY", before, after, targets: covered });
    expect(commit.dispatch).toEqual({ action: "translateSelection", args: { mode, ids: [target], dx: 0, dy: 1, dz: 0 } });
  }
});

test("whole-object previews follow an explicitly authored selection pivot", () => {
  const position = fixture.placement.position as [number, number, number];
  const pivot = fixture.pivot as [number, number, number];
  const base = { position, quaternion: [0, 0, 0, 1], scale: [1, 2, 1] } as const;
  const axis = new Vector3().fromArray(fixture.turn.axis);
  const turn = new Quaternion().setFromAxisAngle(axis, fixture.turn.angle);
  const [qx, qy, qz, qw] = turn.toArray();
  const rotate = { kind: "rotate", qx, qy, qz, qw } as const;
  const centre = new Vector3().fromArray(pivot);
  const rotated = new Vector3().fromArray(position).sub(centre).applyAxisAngle(axis, fixture.turn.angle).add(centre);
  expect(new Vector3().fromArray(applyGumballLivePreviewDeltaToPose(base, rotate, pivot).position).distanceTo(rotated)).toBeLessThan(1e-6);
  expect(applyGumballLivePreviewDeltaToPose(base, rotate).position).toEqual(position);
  const [sx, sy, sz] = fixture.stretch as [number, number, number];
  const stretched = new Vector3().fromArray(position).sub(centre).multiply(new Vector3(sx, sy, sz)).add(centre);
  const scale = applyGumballLivePreviewDeltaToPose(base, { kind: "scale", sx, sy, sz }, pivot);
  expect(scale.position).toEqual(stretched.toArray());
  expect(scale.scale).toEqual([sx, 2 * sy, sz]);
});

test("component previews bound position uploads and update shared line endpoint storage once", () => {
  const values = Array.from({ length: upload.vertexCount * 3 }, (_, at) => at);
  const ids = Array.from({ length: upload.vertexCount }, (_, at) => at);
  const geometry = new BufferGeometry().setAttribute("position", new Float32BufferAttribute(values, 3));
  bindWorldComponentVertices(geometry, ids);
  const mesh = new Mesh(geometry);
  const wide = new Mesh(new LineSegmentsGeometry().setPositions(values));
  wide.userData.worldComponentLineSource = geometry;
  const root = new Group().add(mesh, wide);
  const delta = { kind: "translate", dx: 0, dy: 1, dz: 0 } as const;
  const check = (selected: readonly number[], expected: typeof upload.sparseRanges) => {
    const preview = createWorldComponentPreview(selected);
    presentComponentSample(preview, root, delta, [0, 0, 0]);
    const positions = mesh.geometry.getAttribute("position");
    const start = wide.geometry.getAttribute("instanceStart");
    const end = wide.geometry.getAttribute("instanceEnd");
    if (!("data" in start) || !("data" in end) || !("updateRanges" in positions)) throw Error("Unexpected preview attributes");
    expect(start.data).toBe(end.data);
    const version = start.data.version;
    expect(positions.updateRanges).toEqual(expected);
    expect(start.data.updateRanges).toEqual(expected);
    const wanted = new Float32BufferAttribute(values, 3);
    for (const id of selected) wanted.setY(id, wanted.getY(id) + 1);
    expect(positions.array).toEqual(wanted.array);
    expect(start.data.array).toEqual(wanted.array);
    presentComponentSample(preview, root, delta, [0, 0, 0]);
    presentComponentSample(preview, root, null, [0, 0, 0]);
    expect(mesh.geometry.getAttribute("position")).toBe(positions);
    expect(positions.updateRanges).toEqual(expected);
    expect(start.data.updateRanges).toEqual(expected);
    expect(start.data.version).toBe(version + 1);
    expect([...positions.array]).toEqual(values);
    expect([...start.data.array]).toEqual(values);
    preview.dispose();
  };
  check(upload.sparse, upload.sparseRanges);
  check(Array.from({ length: upload.fragmentedCount }, (_, at) => at * upload.fragmentedStep), upload.fragmentedRanges);
});

for (const row of selections) test(row.name + " selection presents one complete preview and restores the original mesh", () => {
  const targets = componentPreviewTargetsV1(row.selection);
  expect(targets?.map(target => target.instanceId)).toEqual(row.ids);
  if (!targets?.length) return;
  const source = new BufferGeometry();
  source.setAttribute("position", new Float32BufferAttribute(positions, 3));
  bindWorldComponentVertices(source, vertexIds);
  const members = targets.map(target => {
    const mesh = new Mesh(source);
    const root = new Group().add(mesh);
    const draw = createWorldComponentPreview(target.vertexIds);
    return { mesh, target, ...draw, stage: (dx: number) => draw.stage(root, { kind: "translate", dx, dy: 0, dz: 0 }, [0, 0, 0]) };
  });
  let frames = 0;
  const group = createComponentPreviewGroupV1(members, () => true, () => { frames++; });
  group.submit(2);
  while (group.step(1)) {
    expect(frames).toBe(0);
    for (const member of members) expect(member.mesh.geometry).toBe(source);
  }
  expect(frames).toBe(1);
  for (const { mesh, target } of members) {
    vertexIds.forEach((id, index) => {
      const expected = new Vector3().fromArray(positions, 3 * index);
      if (target.vertexIds.includes(id)) expected.add(new Vector3(2, 0, 0));
      expect(new Vector3().fromBufferAttribute(mesh.geometry.getAttribute("position"), index)).toEqual(expected);
    });
  }
  group.dispose();
  for (const member of members) expect(member.mesh.geometry).toBe(source);
});

test("uses each bound draw's placement and refuses a staged sample after its placement changes", () => {
  const mesh = new BufferGeometry().setAttribute("position", new Float32BufferAttribute(nested.positions, 3));
  bindWorldComponentVertices(mesh, nested.vertexIds);
  const draw = new Mesh(mesh);
  draw.position.fromArray(nested.meshPosition);
  const parent = new Group().add(draw);
  parent.position.fromArray(nested.parentPosition);
  parent.quaternion.setFromAxisAngle(new Vector3().fromArray(nested.parentAxis), nested.parentAngle);
  const root = new Group().add(parent);
  root.position.fromArray(nested.rootPosition);
  root.scale.fromArray(nested.rootScale);
  const [dx, dy, dz] = nested.delta;
  const delta = { kind: "translate", dx, dy, dz } as const;
  const preview = createWorldComponentPreview([nested.selectedId]);
  try {
    const wanted = (index: number) => {
      const point = new Vector3().fromArray(nested.positions, index * 3);
      return nested.vertexIds[index] === nested.selectedId
        ? draw.worldToLocal(draw.localToWorld(point).add(new Vector3().fromArray(nested.delta)))
        : point;
    };
    presentComponentSample(preview, root, delta, [0, 0, 0]);
    for (const [index] of nested.vertexIds.entries()) {
      const actual = new Vector3().fromBufferAttribute(draw.geometry.getAttribute("position"), index);
      expect(actual.distanceTo(wanted(index))).toBeLessThan(1e-5);
    }
    const visible = draw.geometry;
    const staged = preview.stage(root, delta, [0, 0, 0]);
    let step = staged.next();
    while (!step.done) step = staged.next();
    expect(step.value).toBe(true);
    parent.position.x = nested.newParentX;
    expect(preview.canPresent()).toBe(false);
    preview.present();
    expect(draw.geometry).toBe(visible);
  } finally { preview.dispose(); }
  expect(draw.geometry).toBe(mesh);
  expect([...mesh.getAttribute("position").array]).toEqual(nested.positions);
});

test("component preview uploads every changed position and normal in interleaved storage", () => {
  const data = new InterleavedBuffer(new Float32Array(interleaved.values), 6);
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new InterleavedBufferAttribute(data, 3, 0));
  geometry.setAttribute("normal", new InterleavedBufferAttribute(data, 3, 3));
  bindWorldComponentVertices(geometry, interleaved.ids);
  const mesh = new Mesh(geometry), root = new Group().add(mesh);
  const preview = createWorldComponentPreview([interleaved.selected]);
  try {
    presentComponentSample(preview, root, { kind: "translate", dx: 0, dy: 0, dz: 1 }, [0, 0, 0]);
    const position = mesh.geometry.getAttribute("position"), normal = mesh.geometry.getAttribute("normal");
    if (!("data" in position) || !("data" in normal)) throw Error("Expected interleaved attributes");
    expect(position.data).toBe(normal.data);
    const expected = new Triangle(new Vector3(0, 0, 0), new Vector3(1, 0, 0), new Vector3(0, 1, 1)).getNormal(new Vector3());
    for (let i = 0; i < 3; i++) expect(new Vector3().fromBufferAttribute(normal, i).distanceTo(expected)).toBeLessThan(1e-6);
    for (const index of interleaved.changedOffsets) {
      expect(position.data.updateRanges.some(range => range.count > 0 && range.start <= index && index < range.start + range.count)).toBe(true);
    }
  } finally { preview.dispose(); }
});

test("clearing or invalidating vertex bindings cancels a staged component preview", () => {
  for (const replacement of [undefined, rebind.invalidIds]) {
    const geometry = new BufferGeometry().setAttribute("position", new Float32BufferAttribute(rebind.positions, 3));
    bindWorldComponentVertices(geometry, rebind.ids);
    const mesh = new Mesh(geometry), root = new Group().add(mesh);
    const preview = createWorldComponentPreview([rebind.selected]);
    try {
      const stage = preview.stage(root, { kind: "translate", dx: 0, dy: 0, dz: 1 }, [0, 0, 0]);
      let step = stage.next();
      while (!step.done) step = stage.next();
      expect(step.value).toBe(true);
      bindWorldComponentVertices(geometry, replacement);
      expect(preview.canPresent()).toBe(false);
      preview.present();
      expect(mesh.geometry).toBe(geometry);
      const fresh = createWorldComponentPreview([rebind.selected]);
      try {
        const next = fresh.stage(root, { kind: "translate", dx: 0, dy: 0, dz: 1 }, [0, 0, 0]);
        let result = next.next();
        while (!result.done) result = next.next();
        expect(result.value).toBe(false);
        expect(mesh.geometry).toBe(geometry);
      } finally { fresh.dispose(); }
    } finally { preview.dispose(); }
  }
});
