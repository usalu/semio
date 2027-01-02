import { expect, test } from "bun:test";
import { NodeIO, type Node } from "@gltf-transform/core";
import { validateBytes } from "gltf-validator";
import { BufferAttribute, BufferGeometry, DoubleSide, FrontSide, Mesh, MeshBasicMaterial, PerspectiveCamera, Raycaster, Vector2 } from "three";
import fixture from "./surface-hover-scenes.json" with { type: "json" };
import { surfaceHoverScene, surfacePickNodeName } from "./surface-hover-scenes.ts";

function meshOf(node: Node) {
  const source = node.getMesh()!;
  const primitive = source.listPrimitives()[0]!;
  const geometry = new BufferGeometry()
    .setAttribute("position", new BufferAttribute(primitive.getAttribute("POSITION")!.getArray()!, 3))
    .setIndex(new BufferAttribute(primitive.getIndices()!.getArray()!, 1));
  if (primitive.listTargets().length) {
    geometry.morphTargetsRelative = true;
    geometry.morphAttributes.position = primitive.listTargets()
      .map(target => new BufferAttribute(target.getAttribute("POSITION")!.getArray()!, 3));
  }
  const material = new MeshBasicMaterial({ side: primitive.getMaterial()!.getDoubleSided() ? DoubleSide : FrontSide });
  const mesh = new Mesh(geometry, material);
  mesh.name = node.getName();
  mesh.position.fromArray(node.getTranslation());
  if (mesh.morphTargetInfluences) mesh.morphTargetInfluences = source.getWeights();
  mesh.updateMatrixWorld(true);
  return mesh;
}

for (const spec of fixture.scenes) test(spec.name, async () => {
  const bytes = await surfaceHoverScene(spec);
  const validation = await validateBytes(bytes, { format: "glb" });
  expect(validation.issues.numErrors).toBe(0);
  const root = (await new NodeIO().readBinary(bytes)).getRoot();
  const scene = root.getDefaultScene()!;
  const meshes = scene.listChildren().filter(node => node.getMesh()).map(meshOf);
  expect(meshes.map(mesh => mesh.name)).toEqual([fixture.front.name, fixture.rear.name].map(name => surfacePickNodeName(spec.name, name)));
  expect(meshes[0]!.geometry.index!.count / 3).toBe(spec.triangles);
  expect((meshes[0]!.morphTargetInfluences?.length ?? 0) > 0).toBe(spec.morph);
  expect(root.listAnimations().length).toBe(spec.morph ? 1 : 0);
  const cameras = scene.listChildren().filter(node => node.getCamera());
  expect(cameras.map(node => node.getName())).toEqual(fixture.views.map(view => view.name));
  for (const [index, node] of cameras.entries()) {
    const source = node.getCamera()!;
    const camera = new PerspectiveCamera(source.getYFov() * 180 / Math.PI, 1, source.getZNear(), source.getZFar());
    camera.position.fromArray(node.getTranslation());
    camera.quaternion.fromArray(node.getRotation());
    camera.updateMatrixWorld(true);
    const ray = new Raycaster();
    ray.setFromCamera(new Vector2(), camera);
    expect(ray.intersectObjects(meshes).map(hit => hit.object.name)).toEqual(fixture.views[index]!.hits.map(name => surfacePickNodeName(spec.name, name)));
  }
  for (const mesh of meshes) {
    mesh.geometry.dispose();
    mesh.material.dispose();
  }
});
