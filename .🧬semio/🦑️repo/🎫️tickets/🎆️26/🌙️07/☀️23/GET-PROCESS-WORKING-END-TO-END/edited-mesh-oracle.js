(bytes, format, expected, before, allowOversized = false) => {
  if (!Number.isFinite(expected) || !Number.isFinite(before) || expected <= 0 || expected >= before || (!allowOversized && bytes.length > 24576)) throw Error('invalid volume or import size');
  let triangles = [];
  if (format === 'obj') {
    const points = [];
    for (const line of new TextDecoder().decode(bytes).split(/\r?\n/)) {
      const fields = line.trim().split(/\s+/);
      if (fields[0] === 'v') {
        const point = fields.slice(1, 4).map(Number);
        if (point.length !== 3 || !point.every(Number.isFinite)) throw Error('invalid OBJ vertex');
        points.push(point);
      } else if (fields[0] === 'f') {
        const face = fields.slice(1).map(token => {
          const index = Number(token.split('/')[0]);
          if (!Number.isInteger(index) || index === 0) throw Error('invalid OBJ index');
          return points[index > 0 ? index - 1 : points.length + index];
        });
        if (face.length < 3 || face.some(p => !p)) throw Error('invalid OBJ face');
        for (let i=1; i<face.length-1; i++) triangles.push([face[0], face[i], face[i+1]]);
      }
    }
  } else if (format === 'stl') {
    if (bytes.length < 84) throw Error('truncated STL');
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength), count = view.getUint32(80, true);
    if (!count || bytes.length !== 84 + 50 * count) throw Error('invalid STL length');
    for (let i=0; i<count; i++) triangles.push([0,1,2].map(j=>[0,1,2].map(k=>view.getFloat32(84+i*50+12+j*12+k*4, true))));
  } else if (format === 'glb') {
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    if (bytes.length < 28 || view.getUint32(0,true)!==0x46546c67 || view.getUint32(4,true)!==2 || view.getUint32(8,true)!==bytes.length || view.getUint32(16,true)!==0x4e4f534a) throw Error('invalid GLB header');
    const jsonLength=view.getUint32(12,true), chunk=20+jsonLength;
    if (chunk+8>bytes.length || view.getUint32(chunk+4,true)!==0x004e4942 || chunk+8+view.getUint32(chunk,true)!==bytes.length) throw Error('invalid GLB binary chunk');
    const doc=JSON.parse(new TextDecoder().decode(bytes.subarray(20,chunk)));
    if (doc.meshes?.length!==1 || doc.meshes[0].primitives?.length!==1 || doc.nodes?.length!==1 || doc.nodes[0].mesh!==0 || doc.nodes[0].matrix || doc.nodes[0].translation || doc.nodes[0].rotation || doc.nodes[0].scale) throw Error('unsupported GLB scene');
    const primitive=doc.meshes[0].primitives[0], pos=doc.accessors[primitive.attributes.POSITION], idx=doc.accessors[primitive.indices], bin=chunk+8;
    if ((primitive.mode??4)!==4 || pos?.type!=='VEC3' || pos.componentType!==5126 || idx?.type!=='SCALAR' || ![5123,5125].includes(idx.componentType) || idx.count%3) throw Error('unsupported GLB primitive');
    const positionView=doc.bufferViews[pos.bufferView], indexView=doc.bufferViews[idx.bufferView];
    if (!positionView || !indexView || positionView.buffer!==0 || indexView.buffer!==0 || positionView.byteStride || indexView.byteStride) throw Error('unsupported GLB buffers');
    const p0=bin+(positionView.byteOffset||0)+(pos.byteOffset||0), i0=bin+(indexView.byteOffset||0)+(idx.byteOffset||0), stride=idx.componentType===5123?2:4;
    if (p0+pos.count*12>bytes.length || i0+idx.count*stride>bytes.length) throw Error('truncated GLB buffer');
    const point=index=>{if(index>=pos.count)throw Error('invalid GLB index');return [0,1,2].map(k=>view.getFloat32(p0+index*12+k*4,true))};
    const read=index=>stride===2?view.getUint16(i0+index*stride,true):view.getUint32(i0+index*stride,true);
    for(let i=0;i<idx.count;i+=3)triangles.push([point(read(i)),point(read(i+1)),point(read(i+2))]);
    const edges=new Map();
    for(const triangle of triangles)for(let i=0;i<3;i++){
      const u=triangle[i].join(','),v=triangle[(i+1)%3].join(',');
      if(u===v)throw Error('degenerate GLB edge');
      const key=u<v?u+'|'+v:v+'|'+u, state=edges.get(key)||[0,0];state[0]++;state[1]+=u<v?1:-1;edges.set(key,state);
    }
    if([...edges.values()].some(([count,direction])=>count!==2||direction!==0))throw Error('GLB mesh is not closed and oriented');
  } else throw Error('unsupported mesh');
  if (triangles.length < 4) throw Error('insufficient triangles');
  let signed = 0;
  for (const [a,b,c] of triangles) {
    if (![...a,...b,...c].every(Number.isFinite)) throw Error('invalid coordinates');
    signed += (a[0]*(b[1]*c[2]-b[2]*c[1])+a[1]*(b[2]*c[0]-b[0]*c[2])+a[2]*(b[0]*c[1]-b[1]*c[0]))/6;
  }
  const volume = Math.abs(signed), removed = before - expected;
  if (!Number.isFinite(volume) || Math.abs(volume-expected) > Math.max(0.00015, removed*0.15) || volume >= before-removed*0.5) throw Error('exported volume does not match edited stock');
  return {volume, triangles:triangles.length, bytes:bytes.length};
}
