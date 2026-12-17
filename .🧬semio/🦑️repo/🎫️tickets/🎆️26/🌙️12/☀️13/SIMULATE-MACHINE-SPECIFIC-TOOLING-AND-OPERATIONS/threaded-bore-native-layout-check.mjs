import { readFile } from "node:fs/promises";
import { Vector3 } from "three";
const f=JSON.parse(await readFile(process.argv[2] ?? "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/threaded-bore-envelope.json","utf8"));
const {width,depth,height}=f.stock,{minorRadius,majorRadius,pitch,entryLead,exitLead}=f.tap,{angularSegments:N,axialSegments:M}=f.sampling;
const vs=[],ts=[], add=(x,y,z)=>vs.push(new Vector3(x,y,z)), ring=(k,j)=>2*N+k*N+j%N;
for(const z of [0,height])for(let j=0;j<N;j++){const t=-j*2*Math.PI/N,c=Math.cos(t),s=Math.sin(t), rr=Math.min(c===0?Infinity:Math.abs(width/2/c),s===0?Infinity:Math.abs(depth/2/s));add(rr*c,rr*s,z);}
for(let k=0;k<=M;k++){const z=height*k/M,w=Math.min(1,z/exitLead,(height-z)/entryLead);for(let j=0;j<N;j++){const t=-j*2*Math.PI/N,q=z/pitch-t/(2*Math.PI),phase=q-Math.floor(q),r=minorRadius+(majorRadius-minorRadius)*w*(1-Math.abs(2*phase-1));add(r*Math.cos(t),r*Math.sin(t),z);}}
for(let j=0;j<N;j++){const q=(j+1)%N,ob=j,on=q,ot=N+j,tn=N+q,ib=ring(0,j),ibn=ring(0,q),it=ring(M,j),itn=ring(M,q);ts.push([ot,it,itn],[ot,itn,tn],[ob,ibn,ib],[ob,on,ibn],[ob,tn,on],[ob,ot,tn]);for(let k=0;k<M;k++)ts.push([ring(k,j),ring(k,q),ring(k+1,q)],[ring(k,j),ring(k+1,q),ring(k+1,j)]);}
if(ts.length*3>300000)throw Error("native mesh importer index limit");
const edges=new Map();let signed=0;for(const [a,b,c] of ts){signed+=vs[a].dot(new Vector3().crossVectors(vs[b],vs[c]))/6;for(const [u,v] of [[a,b],[b,c],[c,a]]){const k=u<v?u+":"+v:v+":"+u,e=edges.get(k)??[0,0];e[0]++;e[1]+=u<v?1:-1;edges.set(k,e);}}
for(const [k,[count,balance]] of edges)if(count!==2||balance!==0)throw Error(`bad edge ${k}: ${count},${balance}`);
const parent=Int32Array.from({length:vs.length},(_,i)=>i), find=i=>{while(parent[i]!==i){parent[i]=parent[parent[i]];i=parent[i];}return i;};
for(const key of edges.keys()){const [a,b]=key.split(":").map(Number),x=find(a),y=find(b);if(x!==y)parent[x]=y;}
if(new Set(Array.from(parent,(_,i)=>find(i))).size!==1 || vs.length-edges.size+ts.length!==0)throw Error("thread mesh is disconnected or has unexpected Euler characteristic");
const fv=vs.map(v=>new Vector3(Math.fround(v.x),Math.fround(v.y),Math.fround(v.z)));
const coords=new Map(),key=v=>[v.x,v.y,v.z].map(x=>x===0?0:x).join(",");
for(const [a,b,c] of ts){
  const normal=new Vector3().subVectors(vs[b],vs[a]).cross(new Vector3().subVectors(vs[c],vs[a])).normalize();
  normal.set(Math.fround(normal.x),Math.fround(normal.y),Math.fround(normal.z));
  const quantized=new Vector3().subVectors(fv[b],fv[a]).cross(new Vector3().subVectors(fv[c],fv[a]));
  if(!(quantized.length()>0)||quantized.dot(normal)<=0)throw Error("quantized triangle collapses or reverses its face normal");
  for(const [u,v] of [[a,b],[b,c],[c,a]]){const x=key(fv[u]),y=key(fv[v]),k=x<y?x+"|"+y:y+"|"+x,e=coords.get(k)??[0,0];e[0]++;e[1]+=x<y?1:-1;coords.set(k,e);}
}
for(const [k,[count,balance]] of coords)if(count!==2||balance!==0)throw Error(`bad quantized edge ${k}: ${count},${balance}`);
if(signed<=0||Math.abs(signed-f.expected.remainingVolume)>f.expected.removedVolume*f.sampling.maxRemovedVolumeRelativeError)throw Error(`volume ${signed}`);
console.log(JSON.stringify({vertices:vs.length,triangles:ts.length,indices:ts.length*3,edges:edges.size,quantizedEdges:coords.size,signedVolume:signed,analyticVolume:f.expected.remainingVolume,absoluteVolumeError:Math.abs(signed-f.expected.remainingVolume)},null,2));
