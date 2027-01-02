import { BufferAttribute, BufferGeometry } from "three";
import { MeshBVH } from "three-mesh-bvh";

for (const groups of [1, 128]) {
  const triangles = 12_288, geometry = new BufferGeometry();
  const positions = new Float32Array(triangles * 9), indices = new Uint32Array(triangles * 3);
  for (let i = 0; i < triangles; i++) {
    const x = i % 128, y = Math.floor(i / 128);
    positions.set([x,y,0,x+0.8,y,0,x,y+0.8,0], i * 9);
    indices.set([i*3,i*3+1,i*3+2], i * 3);
  }
  geometry.setAttribute("position", new BufferAttribute(positions, 3));
  geometry.setIndex(new BufferAttribute(indices, 1));
  const per = triangles / groups;
  for (let i = 0; i < groups; i++) geometry.addGroup(i * per * 3, per * 3, i);
  const sizes: Record<string, number> = {};
  const globals = globalThis as unknown as Record<string, any>;
  const names = ["ArrayBuffer", "Float32Array", "Uint32Array", "Uint16Array", "Uint8Array"];
  const original = new Map<string, any>();
  for (const name of names) {
    const ctor = globals[name]; original.set(name, ctor);
    globals[name] = new Proxy(ctor, { construct(target, args, newTarget) {
      if (typeof args[0] === "number") sizes[name] = (sizes[name] ?? 0) + args[0] * (target.BYTES_PER_ELEMENT ?? 1);
      return Reflect.construct(target, args, newTarget);
    } });
  }
  const before = process.memoryUsage(), start = performance.now();
  let tree: MeshBVH;
  try { tree = new MeshBVH(geometry, { indirect: true }); }
  finally { for (const [name, ctor] of original) globals[name] = ctor; }
  const after = process.memoryUsage(), serialized = MeshBVH.serialize(tree!, { cloneBuffers: false });
  const output = serialized.roots.reduce((sum, root) => sum + root.byteLength, 0) + (serialized.indirectBuffer?.byteLength ?? 0);
  console.log(JSON.stringify({ triangles, groups, inputBytes: positions.byteLength + indices.byteLength, constructorRequests: sizes, outputBytes: output, rssDelta: after.rss - before.rss, elapsedMs: +(performance.now() - start).toFixed(2) }));
  geometry.dispose();
}
