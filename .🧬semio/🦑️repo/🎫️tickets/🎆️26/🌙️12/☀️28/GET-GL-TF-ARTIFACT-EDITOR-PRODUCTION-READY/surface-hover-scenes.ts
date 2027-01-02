import { Document, NodeIO } from "@gltf-transform/core";
import { PlaneGeometry } from "three";
import fixture from "./surface-hover-scenes.json" with { type: "json" };

export const surfacePickNodeName = (scene: string, name: string) => `${name} · ${scene}`;

export async function surfaceHoverScene(spec: typeof fixture.scenes[number]) {
  const document = new Document();
  const buffer = document.createBuffer();
  const accessor = (type: "SCALAR" | "VEC3", values: Uint16Array<ArrayBuffer> | Uint32Array<ArrayBuffer> | Float32Array<ArrayBuffer>) =>
    document.createAccessor().setType(type).setArray(values).setBuffer(buffer);
  const surface = (size: number, segments: number) => {
    const geometry = new PlaneGeometry(size, size, segments, segments);
    const positions = (geometry.getAttribute("position").array as Float32Array).slice();
    const indices = (geometry.getIndex()!.array as Uint16Array | Uint32Array).slice();
    geometry.dispose();
    return { positions, indices, primitive: document.createPrimitive()
      .setAttribute("POSITION", accessor("VEC3", positions)).setIndices(accessor("SCALAR", indices)) };
  };

  const front = surface(fixture.front.size, spec.segments);
  const delta = spec.morph ? new Float32Array(front.positions.length) : undefined;
  for (let i = 0; i < front.positions.length; i += 3) {
    const x = front.positions[i]!, y = front.positions[i + 1]!;
    front.positions[i + 2] = 0.1 * Math.sin(2 * x) * Math.cos(3 * y);
    if (delta) delta[i + 2] = 0.12 + 0.04 * x;
  }
  front.primitive.setMaterial(document.createMaterial().setBaseColorFactor([0.75, 0.17, 0.08, 1]));
  const frontMesh = document.createMesh().addPrimitive(front.primitive);
  const frontNode = document.createNode(surfacePickNodeName(spec.name, fixture.front.name)).setMesh(frontMesh);
  if (delta) {
    front.primitive.addTarget(document.createPrimitiveTarget().setAttribute("POSITION", accessor("VEC3", delta)));
    frontMesh.setWeights([0.5]);
    const sampler = document.createAnimationSampler()
      .setInput(accessor("SCALAR", new Float32Array([0, 1])))
      .setOutput(accessor("SCALAR", new Float32Array([0, 1])));
    document.createAnimation("Grid bend").addSampler(sampler)
      .addChannel(document.createAnimationChannel().setSampler(sampler).setTargetNode(frontNode).setTargetPath("weights"));
  }

  const rear = surface(fixture.rear.size, 1);
  rear.primitive.setMaterial(document.createMaterial().setDoubleSided(true).setBaseColorFactor([0.12, 0.45, 0.79, 1]));
  const rearNode = document.createNode(surfacePickNodeName(spec.name, fixture.rear.name))
    .setMesh(document.createMesh().addPrimitive(rear.primitive))
    .setTranslation([0, 0, fixture.rear.depth]);
  const scene = document.createScene(spec.name).addChild(frontNode).addChild(rearNode);
  const [x, y] = fixture.rayXY;
  for (const { name, z, rotation: [qx, qy, qz, qw] } of fixture.views) {
    const camera = document.createCamera().setType("perspective").setYFov(Math.PI / 4).setZNear(0.1).setZFar(100);
    scene.addChild(document.createNode(name).setCamera(camera)
      .setTranslation([x!, y!, z]).setRotation([qx!, qy!, qz!, qw!]));
  }
  document.getRoot().setDefaultScene(scene);
  return new NodeIO().writeBinary(document);
}
