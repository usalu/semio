const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("visible bounds anchor");return s.replace(a,()=>b)};
export function source(input:string):string{
 return replace(input,`  const meshes: IfcTriangleMesh[] = [];
  let work = 0;
  for (const [index, mesh] of view.meshes.entries()) {
    if (index % 1024 === 0) await ifcCheckpoint(control, "preview-visibility", index, view.meshes.length);
    if (mesh.productId !== undefined && hidden.has(String(mesh.productId))) continue;
    meshes.push(mesh);
    work += mesh.positions.length + mesh.indices.length / 3;
  }
  control.signal.throwIfAborted();
  return { hidden, view: { ...view, meshes, work } };`,`  const meshes: IfcTriangleMesh[] = [];
  let work = 0, bounds: MeshBounds | undefined, complete = true;
  for (const [index, mesh] of view.meshes.entries()) {
    if (index % 1024 === 0) await ifcCheckpoint(control, "preview-visibility", index, view.meshes.length);
    if (mesh.productId !== undefined && hidden.has(String(mesh.productId))) continue;
    meshes.push(mesh);
    work += mesh.positions.length + mesh.indices.length / 3;
    const part = view.meshBounds.get(mesh);
    if (!part) { if (mesh.positions.length) complete = false; continue; }
    let valid = true;
    for (let axis = 0; axis < 3; axis++) if (!Number.isFinite(part.min[axis]) || !Number.isFinite(part.max[axis]) || part.min[axis]! > part.max[axis]!) { valid = false; break; }
    if (!valid) { complete = false; continue; }
    if (!bounds) bounds = { min: [...part.min], max: [...part.max] };
    else for (let axis = 0; axis < 3; axis++) {
      bounds.min[axis] = Math.min(bounds.min[axis]!, part.min[axis]!);
      bounds.max[axis] = Math.max(bounds.max[axis]!, part.max[axis]!);
    }
  }
  control.signal.throwIfAborted();
  return { hidden, view: { ...view, meshes, work, bounds: complete && bounds ? bounds : view.bounds } };`);
}
