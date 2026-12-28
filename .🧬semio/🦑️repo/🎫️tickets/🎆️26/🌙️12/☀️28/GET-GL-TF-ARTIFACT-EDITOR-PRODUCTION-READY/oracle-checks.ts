import assert from "node:assert/strict";
import { resolve } from "node:path";
import { Document, getBounds, NodeIO, Primitive } from "@gltf-transform/core";
import { validateBytes } from "gltf-validator";
import { Euler, Matrix4, Quaternion, Vector3 } from "three";
import Ajv from "ajv";
import { getByRole } from "@testing-library/dom";
import { JSDOM } from "jsdom";

const subset = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any");
const inputLabels: { locale: string; caption: string }[] = await Bun.file(resolve(subset, "👁️viewer/🧩️surface/🌲️panels/🧪️tests/🔣️labels.json")).json();
for (const { locale, caption } of inputLabels) {
  const dom = new JSDOM('<div role="treeitem"><span></span><input type="text"></div>');
  const body = dom.window.document.body;
  dom.window.document.documentElement.lang = locale;
  body.querySelector("span")!.textContent = caption;
  const input = body.querySelector("input")!;
  input.setAttribute("aria-label", caption);
  assert.equal(getByRole(body, "textbox", { name: caption }), input);
  dom.window.close();
}
const view = await Bun.file(resolve(subset, "✏️editor/🧪️tests/🔬️unit/🧫️snapshot-view.json")).json();
const retainedMask = new Ajv().compile({ type: "string", not: { pattern: "^5:first:" } });
for (const kind of ["hidden", "folded"] as const) {
  const entries = [view.document, view.other].map(id => `${Buffer.byteLength(id)}:${id}:${view.count}:${view[kind].join(",")}`);
  assert.deepEqual(entries.filter(entry => retainedMask(entry)), view.afterReplace[kind]);
}
assert.equal(7 + 1, view.afterReplace.frameEpoch);
const cameraFixture = await Bun.file(resolve(subset, "✏️editor/🎮️commands/🧫️fixtures/🎥️.json")).json();
for (const testCase of cameraFixture.cases.filter((item: { refused?: boolean }) => !item.refused)) {
  const document = structuredClone(cameraFixture.document);
  const camera = document.cameras[testCase.camera];
  if (testCase.expected === null) {
    delete camera[camera.type][testCase.field];
  } else {
    camera[camera.type][testCase.field] = testCase.expected;
  }
  const bytes = new TextEncoder().encode(JSON.stringify(document));
  const report = await validateBytes(bytes, { format: "gltf" });
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
}

const boundsFixture = await Bun.file(resolve(subset, "👁️viewer/🧩️surface/👓️view/🧫️fixtures/📦️.json")).json();
const model = new Document();
const positions = model.createAccessor().setType("VEC3").setArray(Float32Array.from(boundsFixture.positions));
const segment = model.createPrimitive().setMode(Primitive.Mode.LINES).setAttribute("POSITION", positions);
const mesh = model.createMesh().addPrimitive(segment);
const viewNode = model.createNode().setMesh(mesh).setRotation([Math.SQRT1_2, 0, 0, Math.SQRT1_2]);
const bounds = getBounds(model.createScene().addChild(viewNode));
const rounded = (values: number[]) => values.map(value => Math.round(value * 1e9) / 1e9);
assert.deepEqual(rounded(bounds.min), boundsFixture.minimum);
assert.deepEqual(rounded(bounds.max), boundsFixture.maximum);

const transformFixture = await Bun.file(resolve(subset, "✏️editor/🎮️commands/🧫️fixtures/📐️.json")).json();
const matrix = new Matrix4().fromArray(transformFixture.document.nodes[0].matrix);
const position = new Vector3().setFromMatrixPosition(matrix);
position.setComponent(["x", "y", "z"].indexOf(transformFixture.args.axis), Number(transformFixture.args.value.replace(",", ".")));
assert.deepEqual(matrix.setPosition(position).toArray(), transformFixture.expected);

const sceneFixture = await Bun.file(resolve(subset, "✏️editor/🎮️commands/🧫️fixtures/🎬️.json")).json();
const io = new NodeIO();
for (const testCase of sceneFixture.cases) {
  const document = await io.readJSON({ json: structuredClone(sceneFixture.document), resources: {} });
  const scene = document.createScene();
  document.getRoot().setDefaultScene(scene);
  if (testCase.tool === "gltfAddNode") scene.addChild(document.createNode());
  const { json } = await io.writeJSON(document);
  assert.equal(json.scene, 0);
  assert.equal(json.nodes?.length ?? 0, testCase.nodes);
  assert.deepEqual(json.scenes?.[0]?.nodes ?? [], testCase.roots);
}
const sceneSwitch = await io.readJSON({ json: sceneFixture.switch.document, resources: {} });
for (const index of sceneFixture.switch.sequence) {
  sceneSwitch.getRoot().setDefaultScene(sceneSwitch.getRoot().listScenes()[index]!);
  const { json } = await io.writeJSON(sceneSwitch);
  assert.equal(json.scene, index);
}
const interpolationFixture = await Bun.file(resolve(subset, "✏️editor/🎮️commands/🧫️fixtures/⏯️.json")).json();
const { byteStride, storedFloats, positions: stridedPositions } = interpolationFixture.positionView;
const storedView = new Uint8Array(storedFloats.length * Float32Array.BYTES_PER_ELEMENT);
const storedData = new DataView(storedView.buffer);
storedFloats.forEach((value: number, index: number) => storedData.setFloat32(index * 4, value, true));
const stridedMesh = await io.readJSON({
  json: {
    asset: { version: "2.0" },
    buffers: [{ uri: "positions.bin", byteLength: storedView.byteLength }],
    bufferViews: [{ buffer: 0, byteLength: storedView.byteLength, byteStride, target: 34962 }],
    accessors: [{ bufferView: 0, componentType: 5126, type: "VEC3", count: stridedPositions.length / 3 }],
  },
  resources: { "positions.bin": storedView },
});
assert.deepEqual(Array.from(stridedMesh.getRoot().listAccessors()[0]?.getArray() ?? []), stridedPositions);
const creation = await Bun.file(resolve(subset, "🧬️schema/🧬️mutations/🧩️composite/🎞️animation/🔣️fixture.json")).json();
await validateTrack({ kind: "VEC3", path: "translation" }, [0, creation.duration], [...creation.start, ...creation.end], "LINEAR");
const transformClips = new Document();
for (const track of creation.otherTracks) {
  const { x, y, z, duration } = track.args;
  const radians = (degrees: number) => degrees * Math.PI / 180;
  const values = track.path === "rotation"
    ? [0, 0, 0, 1, ...new Quaternion().setFromEuler(new Euler(radians(x), radians(y), radians(z))).toArray()]
    : [1, 1, 1, x, y, z];
  assert.deepEqual(Float32Array.from(values), Float32Array.from(track.values));
  await validateTrack(track, [0, duration], values, "LINEAR", transformClips);
}
const [rotationClip] = transformClips.getRoot().listAnimations();
assert.ok(rotationClip);
const retargetArtifact = await io.writeJSON(transformClips);
retargetArtifact.json.nodes = creation.retarget.nodes;
const target = retargetArtifact.json.animations![0]!.channels[0]!.target;
const checkRetarget = async (node: number) => {
  target.node = node;
  return validateBytes(new TextEncoder().encode(JSON.stringify(retargetArtifact.json)), {
    format: "gltf",
    externalResourceFunction: async uri => retargetArtifact.resources[uri]!,
  });
};
const matrixRefusal = await checkRetarget(creation.retarget.refused);
assert.ok(matrixRefusal.issues.messages.some(issue => issue.code.includes("TARGET_NODE_MATRIX")), JSON.stringify(matrixRefusal.issues.messages));
const safeTarget = await checkRetarget(creation.retarget.accepted);
assert.equal(safeTarget.issues.numErrors, 0, JSON.stringify(safeTarget.issues.messages));
rotationClip.dispose();
const retained = (await io.readBinary(await io.writeBinary(transformClips))).getRoot().listAnimations();
assert.equal(retained.length, 1);
assert.equal(retained[0]?.listChannels()[0]?.getTargetPath(), "scale");
for (const testCase of interpolationFixture.cases) {
  if (testCase.expected === null) {
    assert.ok(testCase.times.length < 2 && testCase.to === "CUBICSPLINE");
    continue;
  }
  const stride = testCase.values.length / testCase.times.length;
  const cubic = testCase.to === "CUBICSPLINE";
  let previous: Quaternion | undefined;
  const converted = testCase.times.flatMap((_: number, key: number) => {
    const start = key * stride;
    if (!cubic) return testCase.values.slice(start + stride / 3, start + 2 * stride / 3);
    const values: number[] = testCase.values.slice(start, start + stride);
    if (testCase.path === "rotation") {
      const current = new Quaternion().fromArray(values);
      if (previous && previous.dot(current) < 0) values.forEach((value, index) => { values[index] = value === 0 ? 0 : -value; });
      previous = current.fromArray(values);
    }
    const tangent = Array<number>(stride).fill(0);
    return [...tangent, ...values, ...tangent];
  });
  assert.deepEqual(converted, testCase.expected);

  await validateTrack(testCase, testCase.times, converted, testCase.to);
  for (const edit of testCase.edits ?? []) {
    const times = Array.from(testCase.times) as number[];
    const values = Array.from(testCase.values) as number[];
    const lanes = testCase.from === "CUBICSPLINE" ? 3 : 1;
    const width = values.length / times.length / lanes;
    if (edit.field === "keyDuplicate") {
      const time = times[edit.key]!;
      const next = times[edit.key + 1];
      times.splice(edit.key + 1, 0, next === undefined ? time + 1 : (time + next) / 2);
      const widthWithTangents = width * lanes;
      const offset = edit.key * widthWithTangents;
      const value = values.slice(offset, offset + widthWithTangents);
      if (lanes === 3) {
        value.fill(0, 0, width);
        value.fill(0, 2 * width);
      }
      values.splice(offset + widthWithTangents, 0, ...value);
    } else if (edit.field === "keyRemove") {
      if (edit.refused) {
        assert.ok(times.length <= (lanes === 3 ? 2 : 1));
        continue;
      }
      times.splice(edit.key, 1);
      values.splice(edit.key * width * lanes, width * lanes);
    } else if (edit.field === "keyTime") {
      times[edit.key] = edit.value;
      if (edit.refused) {
        assert.ok(times.some((time, index) => time < 0 || index > 0 && time <= times[index - 1]!));
        continue;
      }
    } else {
      const lane = ["keyIncomingTangent", "keyValue", "keyOutgoingTangent"].indexOf(edit.field);
      if (lanes === 1 && lane !== 1) {
        assert.equal(edit.refused, true);
        continue;
      }
      const offset = (edit.key * lanes + (lanes === 3 ? lane : 0)) * width;
      values[offset + edit.component] = edit.value;
      if (testCase.path === "rotation" && lane === 1) {
        const rotation = new Quaternion().fromArray(values, offset);
        if (rotation.lengthSq() === 0) {
          assert.equal(edit.refused, true);
          continue;
        }
        rotation.normalize().toArray(values, offset);
      }
    }
    assert.ok(!edit.refused);
    assert.deepEqual(Float32Array.from(times), Float32Array.from(edit.times));
    assert.deepEqual(Float32Array.from(values), Float32Array.from(edit.values));
    await validateTrack(testCase, times, values, testCase.from);
  }
}

async function validateTrack(
  testCase: { kind: "SCALAR" | "VEC3" | "VEC4"; path: "rotation" | "translation" | "scale" | "weights" },
  times: number[],
  values: number[],
  interpolation: "LINEAR" | "STEP" | "CUBICSPLINE",
  document = new Document(),
) {
  const root = document.getRoot();
  const buffer = root.listBuffers()[0] ?? document.createBuffer();
  const samples = (type: "SCALAR" | "VEC3" | "VEC4", values: number[]) =>
    document.createAccessor().setType(type).setArray(Float32Array.from(values)).setBuffer(buffer);
  const node = root.listNodes()[0] ?? document.createNode();
  if (!root.getDefaultScene()) root.setDefaultScene(document.createScene().addChild(node));
  if (testCase.path === "weights") {
    const mesh = document.createMesh();
    const primitive = document.createPrimitive().setMode(Primitive.Mode.POINTS);
    primitive.setAttribute("POSITION", samples("VEC3", [0, 0, 0]));
    const count = values.length / times.length / (interpolation === "CUBICSPLINE" ? 3 : 1);
    for (let index = 0; index < count; index++) {
      primitive.addTarget(document.createPrimitiveTarget().setAttribute("POSITION", samples("VEC3", [index + 1, 0, 0])));
    }
    node.setMesh(mesh.addPrimitive(primitive));
  }
  const sampler = document.createAnimationSampler()
    .setInput(samples("SCALAR", times))
    .setOutput(samples(testCase.kind, values))
    .setInterpolation(interpolation);
  const channel = document.createAnimationChannel()
    .setSampler(sampler)
    .setTargetNode(node)
    .setTargetPath(testCase.path);
  document.createAnimation().addSampler(sampler).addChannel(channel);
  const report = await validateBytes(await io.writeBinary(document), { format: "glb" });
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
}
console.log("Accessible input names, camera outputs, viewport bounds, view masks, matrix translation, scene operations, transform clips, interpolation and keyframe edits passed the independent oracles.");
