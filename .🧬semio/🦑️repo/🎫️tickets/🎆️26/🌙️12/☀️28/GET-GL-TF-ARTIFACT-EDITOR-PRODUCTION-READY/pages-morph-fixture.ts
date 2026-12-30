import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Document, NodeIO } from "@gltf-transform/core";
import { validateBytes } from "gltf-validator";

const lawPath = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/🧬️mutations/🧩️composite/🎞️animation/morph-fixture.json";
type Law = { times: number[]; nodeWeights: number[]; meshWeights: number[]; samples: number[]; editedSamples: number[] };
export type MorphInput = { name: string; bytes: Buffer; law: Law; reference: Uint8Array; editedReference: Uint8Array };

export async function morphInput(): Promise<MorphInput> {
  const law = JSON.parse(await readFile(lawPath, "utf8")) as Law;
  const document = new Document(), buffer = document.createBuffer();
  const accessor = (type: "SCALAR" | "VEC3", values: number[]) =>
    document.createAccessor().setType(type).setArray(new Float32Array(values)).setBuffer(buffer);
  const position = [0, 0, 0, 1, 0, 0, 0, 1, 0];
  const primitive = document.createPrimitive().setAttribute("POSITION", accessor("VEC3", position));
  for (const delta of [[0, 0, 0, 0, 0, 0.2, 0, 0, 0], [0, 0, 0, 0, 0, 0, 0, 0, 0.4]]) {
    primitive.addTarget(document.createPrimitiveTarget().setAttribute("POSITION", accessor("VEC3", delta)));
  }
  const mesh = document.createMesh().addPrimitive(primitive).setWeights(law.meshWeights);
  const name = "Morph fixture node";
  const node = document.createNode(name).setMesh(mesh).setWeights(law.nodeWeights);
  document.getRoot().setDefaultScene(document.createScene().addChild(node));
  const io = new NodeIO();
  const bytes = Buffer.from(await io.writeBinary(document));
  const input = accessor("SCALAR", law.times), output = accessor("SCALAR", law.samples);
  const sampler = document.createAnimationSampler().setInput(input).setOutput(output).setInterpolation("LINEAR");
  document.createAnimation().addSampler(sampler).addChannel(document.createAnimationChannel().setSampler(sampler).setTargetNode(node).setTargetPath("weights"));
  const reference = await io.writeBinary(document);
  output.setArray(new Float32Array(law.editedSamples));
  const editedReference = await io.writeBinary(document);
  return { name, bytes, law, reference, editedReference };
}

export async function verifyMorphExport(bytes: Uint8Array, fixture: MorphInput, samples: number[] | null) {
  const report = await validateBytes(bytes, { format: "glb" });
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  const root = (await new NodeIO().readBinary(bytes)).getRoot();
  assert.equal(root.listNodes().length, 1);
  const node = root.listNodes()[0]!;
  assert.equal(node.getName(), fixture.name);
  assert.deepEqual(node.getWeights(), fixture.law.nodeWeights);
  const mesh = node.getMesh();
  assert.ok(mesh);
  assert.deepEqual(mesh.getWeights(), fixture.law.meshWeights);
  const primitive = mesh.listPrimitives()[0]!;
  assert.deepEqual(Array.from(primitive.getAttribute("POSITION")?.getArray() ?? []), [0, 0, 0, 1, 0, 0, 0, 1, 0]);
  assert.equal(primitive.listTargets().length, 2);
  const deltas = [[0, 0, 0, 0, 0, 0.2, 0, 0, 0], [0, 0, 0, 0, 0, 0, 0, 0, 0.4]];
  primitive.listTargets().forEach((target, index) => assert.deepEqual(Array.from(target.getAttribute("POSITION")?.getArray() ?? []), Array.from(new Float32Array(deltas[index]!))));
  if (samples === null) {
    assert.equal(root.listAnimations().length, 0);
    return;
  }
  assert.equal(root.listAnimations().length, 1);
  const channels = root.listAnimations()[0]!.listChannels();
  assert.equal(channels.length, 1);
  const channel = channels[0]!, sampler = channel.getSampler();
  assert.equal(channel.getTargetPath(), "weights");
  assert.equal(channel.getTargetNode(), node);
  assert.equal(sampler?.getInterpolation(), "LINEAR");
  assert.deepEqual(Array.from(sampler?.getInput()?.getArray() ?? []), fixture.law.times);
  assert.deepEqual(Array.from(sampler?.getOutput()?.getArray() ?? []), samples);
}
