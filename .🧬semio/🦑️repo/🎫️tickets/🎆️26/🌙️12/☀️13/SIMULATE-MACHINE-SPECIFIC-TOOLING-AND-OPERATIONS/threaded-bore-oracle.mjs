import { readFile } from "node:fs/promises";
import { ShapeUtils, Vector2, Vector3 } from "three";
const f = JSON.parse(await readFile(process.argv[2] ?? "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/threaded-bore-envelope.json", "utf8"));
const { width, depth, height } = f.stock;
const { minorRadius: r, majorRadius: R, pitch, entryLead, exitLead } = f.tap;
const { angularSegments: N, axialSegments: M, maxSurfaceDeviation } = f.sampling;
function admit(stock,tap,sampling) {
  const {width,depth,height}=stock, {minorRadius:r,majorRadius:R,pitch,entryLead,exitLead}=tap, {angularSegments:N,axialSegments:M,maxSurfaceDeviation:limit}=sampling;
  if (tap.profile!=="triangular" || tap.handedness!=="right" || ![width,depth,height,r,R,pitch,entryLead,exitLead,limit].every(Number.isFinite) || !(0<r && r<R && pitch>0 && entryLead>0 && exitLead>0 && entryLead+exitLead<=height && 2*R<Math.min(width,depth)) || !Number.isInteger(N) || !Number.isInteger(M) || N<8 || M<2 || 2*N*M+2*N+16>100000) return null;
  const a=2*Math.PI/N,b=height/M, quantization=Math.sqrt(3)*Math.max(width/2,depth/2,height)*2**-23, value=R*a*a/8+(R-r)*(a/Math.PI+b*(2/pitch+1/Math.min(entryLead,exitLead)))+quantization;
  return Number.isFinite(value) && value<=limit ? value : null;
}
const invalid=[
  [{}, {pitch:0}, {}], [{}, {majorRadius:r}, {}], [{}, {entryLead:0}, {}],
  [{}, {entryLead:height,exitLead:height}, {}], [{}, {majorRadius:width}, {}], [{}, {}, {maxSurfaceDeviation:1e-9}], [{}, {profile:"unknown"}, {}], [{}, {handedness:"left"}, {}]
];
for(const [stock,tap,sampling] of invalid) if(admit({...f.stock,...stock},{...f.tap,...tap},{...f.sampling,...sampling})!==null) throw Error("invalid thread envelope admitted");
const bound=admit(f.stock,f.tap,f.sampling);
if(bound===null)throw Error("unsupported thread envelope or surface-error budget exceeded");
const phaseErrorBound=height/M+pitch/N;
if(!Number.isFinite(phaseErrorBound)||phaseErrorBound>f.sampling.maxAxialPhaseError)throw Error("pitch-phase budget exceeded");
const delta=R-r, dtheta=2*Math.PI/N, dz=height/M;
const vertices=[], triangles=[];
const vertex=(x,y,z)=>{vertices.push(new Vector3(x,y,z));return vertices.length-1;};
const corner=[[-width/2,-depth/2],[width/2,-depth/2],[width/2,depth/2],[-width/2,depth/2]];
for(const z of [0,height]) for(const [x,y] of corner) vertex(x,y,z);
const ring=(k,j)=>8+k*N+(j%N+N)%N;
for(let k=0;k<=M;k++){
  const z=k*dz, w=Math.min(1,z/exitLead,(height-z)/entryLead);
  for(let j=0;j<N;j++){
    const theta=-j*dtheta, raw=z/pitch-theta/(2*Math.PI), phase=raw-Math.floor(raw);
    const triangle=1-Math.abs(2*phase-1), radius=r+delta*w*triangle;
    vertex(radius*Math.cos(theta),radius*Math.sin(theta),z);
  }
}
const contour=corner.map(([x,y])=>new Vector2(x,y));
const hole=Array.from({length:N},(_,j)=>new Vector2(r*Math.cos(-j*dtheta),r*Math.sin(-j*dtheta)));
const cap=ShapeUtils.triangulateShape(contour,[hole]);
const capIndex=(i,k)=>i<4?(k===0?i:i+4):ring(k,i-4);
for(const tri of cap){
  let [a,b,c]=tri; const points=contour.concat(hole), pa=points[a],pb=points[b],pc=points[c];
  if ((pb.x-pa.x)*(pc.y-pa.y)-(pb.y-pa.y)*(pc.x-pa.x)<0) [b,c]=[c,b];
  triangles.push([capIndex(a,M),capIndex(b,M),capIndex(c,M)]);
  triangles.push([capIndex(a,0),capIndex(c,0),capIndex(b,0)]);
}
for(let i=0;i<4;i++){const j=(i+1)%4;triangles.push([i,j,j+4],[i,j+4,i+4]);}
for(let k=0;k<M;k++)for(let j=0;j<N;j++){const q=(j+1)%N;triangles.push([ring(k,j),ring(k,q),ring(k+1,q)],[ring(k,j),ring(k+1,q),ring(k+1,j)]);}
let sampledDeviation=0;
for(let k=0;k<M;k++)for(let j=0;j<N;j++)for(const [u,v] of [[0.75,0.25],[0.25,0.75]]) {
  const theta=-(j+u)*dtheta,z=(k+v)*dz, raw=z/pitch-theta/(2*Math.PI), phase=raw-Math.floor(raw);
  const weight=Math.min(1,z/exitLead,(height-z)/entryLead),radius=r+delta*weight*(1-Math.abs(2*phase-1));
  const exact=new Vector3(radius*Math.cos(theta),radius*Math.sin(theta),z);
  const a=vertices[ring(k,j)], b=vertices[ring(k,(j+1)%N)], c=vertices[ring(k+1,(j+1)%N)], d=vertices[ring(k+1,j)];
  const approx=u>=v ? a.clone().multiplyScalar(1-u).addScaledVector(b,u-v).addScaledVector(c,v)
                    : a.clone().multiplyScalar(1-v).addScaledVector(c,u).addScaledVector(d,v-u);
  sampledDeviation=Math.max(sampledDeviation,exact.distanceTo(approx));
}
if(sampledDeviation>bound)throw Error(`sampled surface deviation exceeds bound: ${sampledDeviation} > ${bound}`);
const edges=new Map();let signed=0;
for(const [a,b,c] of triangles){
  signed+=vertices[a].dot(new Vector3().crossVectors(vertices[b],vertices[c]))/6;
  for(const [u,v] of [[a,b],[b,c],[c,a]]){const key=u<v?u+":"+v:v+":"+u, e=edges.get(key)??[0,0];e[0]++;e[1]+=u<v?1:-1;edges.set(key,e);}
}
for(const [edge,[count,balance]] of edges) if(count!==2||balance!==0) throw Error(`nonmanifold or reversed edge ${edge}: ${count},${balance}`);
const parent=Int32Array.from({length:vertices.length},(_,i)=>i), find=i=>{while(parent[i]!==i){parent[i]=parent[parent[i]];i=parent[i];}return i;};
for(const key of edges.keys()){const [a,b]=key.split(":").map(Number),x=find(a),y=find(b);if(x!==y)parent[x]=y;}
if(new Set(Array.from(parent,(_,i)=>find(i))).size!==1 || vertices.length-edges.size+triangles.length!==0)throw Error("thread mesh is disconnected or has unexpected Euler characteristic");
if(!(signed>0))throw Error(`inverted volume ${signed}`);
const error=Math.abs(signed-f.expected.remainingVolume);
if(error>f.expected.removedVolume*f.sampling.maxRemovedVolumeRelativeError)throw Error(`mesh volume mismatch ${signed} vs ${f.expected.remainingVolume}`);
console.log(JSON.stringify({vertices:vertices.length,triangles:triangles.length,edges:edges.size,signedVolume:signed,analyticVolume:f.expected.remainingVolume,absoluteVolumeError:error,surfaceErrorBound:bound,phaseErrorBound,sampledDeviation},null,2));
