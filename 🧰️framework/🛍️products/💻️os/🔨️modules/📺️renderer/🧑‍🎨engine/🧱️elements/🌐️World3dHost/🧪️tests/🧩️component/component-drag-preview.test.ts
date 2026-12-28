import { presentComponentSample } from "./present-component-sample.ts";
/** 🖱️ A component drag updates selected authored vertices without editing shared mesh resources. */
import { expect, test } from "bun:test";
import { BufferAttribute as RendererBufferAttribute, BufferGeometry as RendererBufferGeometry } from "@semio-tech/ui-react";
import { BufferGeometry, Float32BufferAttribute, Group, type InterleavedBufferAttribute, Matrix4, Mesh, Quaternion, Vector3 } from "three";
import { LineSegmentsGeometry } from "three-stdlib";
import { bindWorldComponentVertices, createWorldComponentPreview } from "../../🧱️instance-layers/🧬️component-preview/🟦️.ts";
import type { WorldGumballLivePreviewDelta } from "../../🧮️gumball-math/🟦️.ts";
import fixture from "./component-drag-preview.json";

const rounded = (coordinates: readonly number[]) => coordinates.map(value => {
  const roundedValue = Math.round(value * 1e6) / 1e6;
  return roundedValue === 0 ? 0 : roundedValue;
});
const coordinates = (geometry: BufferGeometry) => rounded(Array.from(geometry.getAttribute("position").array));

function worldDelta(delta: WorldGumballLivePreviewDelta | null): Matrix4 {
  const change = new Matrix4();
  if (!delta) return change;
  if (delta.kind === "translate") return change.makeTranslation(delta.dx, delta.dy, delta.dz);
  if (delta.kind === "rotate") change.makeRotationFromQuaternion(new Quaternion(delta.qx, delta.qy, delta.qz, delta.qw));
  else change.makeScale(delta.sx, delta.sy, delta.sz);
  const pivot = new Vector3().fromArray(fixture.pivot);
  return new Matrix4().makeTranslation(pivot.x, pivot.y, pivot.z).multiply(change)
    .multiply(new Matrix4().makeTranslation(-pivot.x, -pivot.y, -pivot.z));
}

test("previews absolute world deltas on one instance and restores its shared geometry", () => {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(fixture.positions.flat(), 3));
  expect(() => bindWorldComponentVertices(geometry, undefined)).not.toThrow();
  bindWorldComponentVertices(geometry, fixture.vertexIds);
  const edited = new Mesh(geometry);
  const untouched = new Mesh(geometry);
  const instance = new Group();
  instance.position.fromArray(fixture.instanceOffset);
  instance.scale.fromArray(fixture.instanceScale);
  instance.add(edited);
  instance.updateMatrixWorld(true);
  const preview = createWorldComponentPreview(fixture.selected);
  let sharedDisposals = 0;
  geometry.addEventListener("dispose", () => sharedDisposals++);
  try {
    for (const step of fixture.steps) {
      const delta = step.delta as WorldGumballLivePreviewDelta | null;
      const transform = edited.matrixWorld.clone().invert().multiply(worldDelta(delta)).multiply(edited.matrixWorld);
      const oracle = fixture.positions.flatMap((position, index) => {
        if (!fixture.selected.includes(fixture.vertexIds[index]!)) return position;
        return new Vector3().fromArray(position).applyMatrix4(transform).toArray();
      });
      const expected = step.positions.flat();
      expect(rounded(oracle)).toEqual(expected);
      presentComponentSample(preview, instance, delta, [fixture.pivot[0]!, fixture.pivot[1]!, fixture.pivot[2]!]);
      expect(coordinates(edited.geometry)).toEqual(expected);
      expect(untouched.geometry).toBe(geometry);
      expect(coordinates(geometry)).toEqual(fixture.positions.flat());
    }
    preview.dispose();
    preview.dispose();
    expect(edited.geometry).toBe(geometry);
    expect(sharedDisposals).toBe(0);
  } finally {
    preview.dispose();
    geometry.dispose();
  }
});

test("stages an oriented sample without changing either shared instance before group presentation", () => {
  const source = new BufferGeometry();
  source.setAttribute("position", new Float32BufferAttribute(fixture.positions.flat(), 3));
  bindWorldComponentVertices(source, fixture.vertexIds);
  const scene = new Group();
  const first = new Group();
  const second = new Group();
  first.position.fromArray(fixture.instanceOffset);
  second.scale.set(-2, 1, 0.5);
  second.position.set(-5, 1, 4);
  const left = new Mesh(source);
  const right = new Mesh(source);
  first.add(left);
  second.add(right);
  scene.add(first, second);
  scene.updateMatrixWorld(true);
  const pivot = fixture.pivot as [number, number, number];
  const frame = new Quaternion().setFromAxisAngle(new Vector3(0, 0, 1), Math.PI / 4);
  const delta = { kind: "scale", sx: 2, sy: 0.5, sz: 1.25 } as const;
  const scale = new Matrix4().makeRotationFromQuaternion(frame).multiply(new Matrix4().makeScale(delta.sx, delta.sy, delta.sz))
    .multiply(new Matrix4().makeRotationFromQuaternion(frame.clone().invert()));
  const around = new Matrix4().makeTranslation(...pivot).multiply(scale).multiply(new Matrix4().makeTranslation(-pivot[0], -pivot[1], -pivot[2]));
  const expected = (mesh: Mesh) => {
    const affine = mesh.matrixWorld.clone().invert().multiply(around).multiply(mesh.matrixWorld);
    return rounded(fixture.positions.flatMap((position, index) => fixture.selected.includes(fixture.vertexIds[index]!)
      ? new Vector3().fromArray(position).applyMatrix4(affine).toArray()
      : position));
  };
  const drain = (job: Generator<void, boolean, void>) => {
    let next = job.next();
    while (!next.done) next = job.next();
    return next.value;
  };
  const a = createWorldComponentPreview(fixture.selected);
  const b = createWorldComponentPreview(fixture.selected);
  try {
    expect(drain(a.stage(first, delta, pivot, frame.toArray()))).toBe(true);
    expect(left.geometry).toBe(source);
    expect(right.geometry).toBe(source);
    expect(a.canPresent()).toBe(true);
    expect(b.canPresent()).toBe(false);
    expect(drain(b.stage(second, delta, pivot, frame.toArray()))).toBe(true);
    expect(right.geometry).toBe(source);
    expect(b.canPresent()).toBe(true);
    a.present();
    b.present();
    expect(coordinates(left.geometry)).toEqual(expected(left));
    expect(coordinates(right.geometry)).toEqual(expected(right));
    expect(left.geometry).not.toBe(right.geometry);

    const previous = left.geometry;
    const reset = a.stage(first, null, pivot);
    expect(reset.next().done).toBe(false);
    expect(left.geometry).toBe(previous);
    expect(a.canPresent()).toBe(false);
    expect(drain(reset)).toBe(true);
    expect(left.geometry).toBe(previous);
    a.present();
    expect(coordinates(left.geometry)).toEqual(fixture.positions.flat());

    expect(drain(b.stage(second, delta, pivot, frame.toArray()))).toBe(true);
    const replacement = source.clone();
    try {
      right.geometry = replacement;
      expect(b.canPresent()).toBe(false);
      b.dispose();
      expect(right.geometry).toBe(replacement);
    } finally {
      replacement.dispose();
    }
  } finally {
    a.dispose();
    b.dispose();
    source.dispose();
  }
});

test("superseding a sample retires an unfinished alternate without displaying it", () => {
  const count = 300;
  const source = new BufferGeometry();
  source.setAttribute("position", new Float32BufferAttribute(Array.from({ length: count }, (_, index) => [index, 0, 0]).flat(), 3));
  const ids = Array.from({ length: count }, (_, index) => index);
  bindWorldComponentVertices(source, ids);
  const object = new Group();
  const mesh = new Mesh(source);
  object.add(mesh);
  const clone = source.clone.bind(source);
  let allocated = 0, retired = 0;
  source.clone = () => {
    allocated += 1;
    const geometry = clone();
    geometry.addEventListener("dispose", () => retired++);
    return geometry;
  };
  const preview = createWorldComponentPreview(ids);
  try {
    const abandoned = preview.stage(object, { kind: "translate", dx: 1, dy: 0, dz: 0 }, [0, 0, 0]);
    while (allocated === 0 && !abandoned.next().done) {}
    expect(allocated).toBe(1);
    expect(mesh.geometry).toBe(source);
    expect(retired).toBe(0);
    const latest = preview.stage(object, { kind: "translate", dx: 9, dy: 0, dz: 0 }, [0, 0, 0]);
    expect(latest.next().done).toBe(false);
    expect(retired).toBe(1);
    expect(abandoned.next().value).toBe(false);
    let status = latest.next();
    while (!status.done) status = latest.next();
    expect(status.value).toBe(true);
    expect(mesh.geometry).toBe(source);
    preview.present();
    expect(mesh.geometry.getAttribute("position").getX(0)).toBe(9);
    preview.dispose();
    expect(retired).toBe(2);
    expect(mesh.geometry).toBe(source);
  } finally {
    preview.dispose();
    source.dispose();
  }
});

test("staging bounds uses local slices without filling shared source caches", () => {
  const count = 512;
  const source = new BufferGeometry();
  const positions = new Float32BufferAttribute(Array.from({ length: count }, (_, index) => [index, 0, 0]).flat(), 3);
  source.setAttribute("position", positions);
  const object = new Group();
  const mesh = new Mesh(source);
  object.add(mesh);
  const ids = Array.from({ length: count }, (_, index) => index);
  bindWorldComponentVertices(source, ids);
  const preview = createWorldComponentPreview([count - 1]);
  const read = positions.getX.bind(positions);
  let reads = 0, largestSlice = 0;
  positions.getX = (index) => { reads++; return read(index); };
  try {
    const job = preview.stage(object, { kind: "translate", dx: 4, dy: 0, dz: 0 }, [0, 0, 0]);
    let status: IteratorResult<void, boolean>;
    do {
      const previousReads = reads;
      status = job.next();
      largestSlice = Math.max(largestSlice, reads - previousReads);
      expect(mesh.geometry).toBe(source);
    } while (!status.done);
    expect(status.value).toBe(true);
    expect(reads).toBeGreaterThanOrEqual(count);
    expect(largestSlice).toBeLessThan(count);
    expect(source.boundingBox).toBeNull();
    expect(source.boundingSphere).toBeNull();
    preview.present();
    const committed = new BufferGeometry().setAttribute("position", positions.clone());
    try {
      committed.getAttribute("position").setX(count - 1, count + 3);
      committed.computeBoundingBox();
      expect(mesh.geometry.boundingBox?.equals(committed.boundingBox!)).toBe(true);
      expect(mesh.geometry.boundingSphere?.containsPoint(new Vector3(count + 3, 0, 0))).toBe(true);
    } finally {
      committed.dispose();
    }
  } finally {
    preview.dispose();
    source.dispose();
  }
});

test("a large detached copy slices typed storage and matches Three's geometry copy", () => {
  const count = 20_000;
  const positions = new Float32Array(count * 3);
  const colors = new Uint8Array(count * 3).fill(127);
  positions[positions.length - 3] = 8;
  const source = new RendererBufferGeometry();
  source.name = "component source";
  source.userData = { layer: "mesh" };
  source.setAttribute("position", new RendererBufferAttribute(positions, 3));
  source.setAttribute("color", new RendererBufferAttribute(colors, 3, true));
  source.setIndex(new RendererBufferAttribute(new Uint32Array([0, 1, count - 1]), 1));
  source.addGroup(0, 3, 5);
  source.setDrawRange(1, 2);
  const standardClone = source.clone.bind(source);
  const expected = standardClone();
  expected.getAttribute("position").setX(count - 1, 11);
  const mesh = new Mesh(source);
  const root = new Group().add(mesh);
  const ids = Uint32Array.from({ length: count }, (_, index) => index);
  bindWorldComponentVertices(source, ids);
  const preview = createWorldComponentPreview([count - 1]);
  const slice = positions.subarray.bind(positions);
  let largestCopy = 0, copies = 0, invokesThreeClone = 0;
  positions.subarray = (start, end) => {
    const range = slice(start, end);
    largestCopy = Math.max(largestCopy, range.byteLength);
    copies++;
    return range;
  };
  source.clone = () => { invokesThreeClone++; return standardClone(); };
  try {
    const job = preview.stage(root, { kind: "translate", dx: 3, dy: 0, dz: 0 }, [0, 0, 0]);
    let status: IteratorResult<void, boolean>;
    do {
      const previousCopies = copies;
      status = job.next();
      expect(copies - previousCopies).toBeLessThanOrEqual(1);
      expect(mesh.geometry).toBe(source);
    } while (!status.done);
    expect(status.value).toBe(true);
    expect(invokesThreeClone).toBe(0);
    expect(copies).toBeGreaterThan(1);
    expect(largestCopy).toBeLessThanOrEqual(64 * 1024);
    preview.present();
    expect(mesh.geometry.name).toBe(expected.name);
    expect(mesh.geometry.userData).toBe(expected.userData);
    expect(mesh.geometry.getIndex()?.array).toEqual(expected.getIndex()?.array);
    expect(mesh.geometry.getAttribute("color").normalized).toBe(true);
    expect(mesh.geometry.getAttribute("color").array).toEqual(expected.getAttribute("color").array);
    expect(mesh.geometry.getAttribute("position").array).toEqual(expected.getAttribute("position").array);
    expect(mesh.geometry.getAttribute("position").array).not.toBe(positions);
    expect(mesh.geometry.groups).toEqual(expected.groups);
    expect(mesh.geometry.drawRange).toEqual(expected.drawRange);
  } finally {
    preview.dispose();
    expected.dispose();
    source.dispose();
  }
});

test("a detached sample refuses a noninvertible instance and a nonfinite delta", () => {
  const source = new BufferGeometry().setAttribute("position", new Float32BufferAttribute([1, 2, 3], 3));
  bindWorldComponentVertices(source, [7]);
  const mesh = new Mesh(source);
  const object = new Group().add(mesh);
  const preview = createWorldComponentPreview([7]);
  const rejected = (delta: WorldGumballLivePreviewDelta) => {
    const job = preview.stage(object, delta, [0, 0, 0]);
    let result = job.next();
    while (!result.done) result = job.next();
    expect(result.value).toBe(false);
    expect(preview.canPresent()).toBe(false);
    expect(mesh.geometry).toBe(source);
  };
  try {
    object.scale.set(0, 1, 1);
    expect(new Matrix4().makeScale(...object.scale.toArray()).determinant()).toBe(0);
    rejected({ kind: "translate", dx: 1, dy: 0, dz: 0 });
    object.scale.set(1, 1, 1);
    rejected({ kind: "translate", dx: Infinity, dy: 0, dz: 0 });
    rejected({ kind: "rotate", qx: 0, qy: 0, qz: 0, qw: 0 });
  } finally {
    preview.dispose();
    source.dispose();
  }
});

test("reuploading an original position buffer invalidates a prepared sample", () => {
  const vertices = new Float32BufferAttribute([1, 0, 0, 2, 0, 0, 1, 1, 0], 3);
  const source = new BufferGeometry().setAttribute("position", vertices);
  bindWorldComponentVertices(source, [7, 8, 9]);
  const mesh = new Mesh(source);
  const root = new Group().add(mesh);
  const preview = createWorldComponentPreview([7]);
  try {
    const job = preview.stage(root, { kind: "translate", dx: 4, dy: 0, dz: 0 }, [0, 0, 0]);
    let result = job.next();
    while (!result.done) result = job.next();
    expect(result.value).toBe(true);
    expect(preview.canPresent()).toBe(true);
    vertices.setX(0, 12);
    vertices.needsUpdate = true;
    expect(preview.canPresent()).toBe(false);
    preview.present();
    expect(mesh.geometry).toBe(source);
    expect(mesh.geometry.getAttribute("position").getX(0)).toBe(12);
  } finally {
    preview.dispose();
    source.dispose();
  }
});

test("large wide-line endpoints copy cooperatively and keep one instanced interleaved buffer", () => {
  const count = 8_000;
  const endpoints = new Float32Array(count * 6);
  endpoints[endpoints.length - 3] = 18;
  const narrow = new BufferGeometry().setAttribute("position", new Float32BufferAttribute(endpoints, 3));
  bindWorldComponentVertices(narrow, Uint32Array.from({ length: count * 2 }, (_, index) => index));
  const wide = new LineSegmentsGeometry().setPositions(endpoints);
  wide.instanceCount = count;
  const original = wide.getAttribute("instanceStart") as InterleavedBufferAttribute;
  const expected = wide.clone();
  const actual = new Mesh(wide);
  actual.userData.worldComponentLineSource = narrow;
  const root = new Group().add(actual);
  const preview = createWorldComponentPreview([count * 2 - 1]);
  const slice = original.data.array.subarray.bind(original.data.array);
  let largestCopy = 0, copies = 0;
  original.data.array.subarray = (start, end) => {
    const range = slice(start, end);
    largestCopy = Math.max(largestCopy, range.byteLength);
    copies++;
    return range;
  };
  expected.getAttribute("instanceEnd").setX(count - 1, 21);
  try {
    const job = preview.stage(root, { kind: "translate", dx: 3, dy: 0, dz: 0 }, [0, 0, 0]);
    let status: IteratorResult<void, boolean>;
    do {
      const previousCopies = copies;
      status = job.next();
      expect(copies - previousCopies).toBeLessThanOrEqual(1);
      expect(actual.geometry).toBe(wide);
    } while (!status.done);
    expect(status.value).toBe(true);
    expect(copies).toBeGreaterThan(1);
    expect(largestCopy).toBeLessThanOrEqual(64 * 1024);
    preview.present();
    const starts = actual.geometry.getAttribute("instanceStart") as InterleavedBufferAttribute;
    const ends = actual.geometry.getAttribute("instanceEnd") as InterleavedBufferAttribute;
    expect(actual.geometry).toBeInstanceOf(LineSegmentsGeometry);
    expect(actual.geometry.instanceCount).toBe(count);
    expect(starts.data).toBe(ends.data);
    expect(starts.data.array).not.toBe(original.data.array);
    expect(starts.data.array).toEqual(expected.getAttribute("instanceStart").array);
    expect(ends.getX(count - 1)).toBe(21);
    expect(wide.getAttribute("instanceEnd").getX(count - 1)).toBe(18);
  } finally {
    preview.dispose();
    expected.dispose();
    narrow.dispose();
    wide.dispose();
  }
});

test("captured component IDs are admitted in bounded slices before geometry changes", () => {
  const count = 512;
  const source = new BufferGeometry().setAttribute("position", new Float32BufferAttribute([1, 0, 0], 3));
  bindWorldComponentVertices(source, [count - 1]);
  const mesh = new Mesh(source);
  const object = new Group().add(mesh);
  let reads = 0;
  const ids = new Proxy(Array.from({ length: count }, (_, index) => index), {
    get(target, key, receiver) {
      if (typeof key === "string" && /^[0-9]+$/u.test(key)) reads++;
      return Reflect.get(target, key, receiver);
    },
  });
  const preview = createWorldComponentPreview(ids);
  try {
    expect(reads).toBe(0);
    const job = preview.stage(object, { kind: "translate", dx: 4, dy: 0, dz: 0 }, [0, 0, 0]);
    let result: IteratorResult<void, boolean>;
    do {
      const previousReads = reads;
      result = job.next();
      expect(reads - previousReads).toBeLessThan(count);
      expect(mesh.geometry).toBe(source);
    } while (!result.done);
    expect(result.value).toBe(true);
    expect(reads).toBe(count);
    preview.present();
    expect(mesh.geometry.getAttribute("position").getX(0)).toBe(5);
  } finally {
    preview.dispose();
    source.dispose();
  }
});
