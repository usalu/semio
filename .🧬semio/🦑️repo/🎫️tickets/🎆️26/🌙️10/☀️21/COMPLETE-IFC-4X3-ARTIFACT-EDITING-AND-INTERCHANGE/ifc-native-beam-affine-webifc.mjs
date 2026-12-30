import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";

const cases=JSON.parse(await readFile(new URL("./ifc-native-beam-affine-cases.json",import.meta.url),"utf8"));
const finite=x=>{if(!Number.isFinite(x))throw Error("nonfinite");return x;};
const add=(a,b)=>a.map((v,i)=>finite(v+b[i])),sub=(a,b)=>a.map((v,i)=>finite(v-b[i])),scale=(a,s)=>a.map(v=>finite(v*s));
const dot=(a,b)=>a.reduce((s,v,i)=>s+v*b[i],0),cross=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
const norm=a=>{const largest=Math.max(...a.map(Math.abs));if(!Number.isFinite(largest)||largest===0)throw Error("direction");const u=a.map(v=>v/largest),n=Math.hypot(...u);return u.map(v=>v/n);};
const identity=()=>[[1,0,0,0],[0,1,0,0],[0,0,1,0],[0,0,0,1]];
const mul=(a,b)=>a.map((row,i)=>row.map((_,j)=>finite(a[i].reduce((s,v,k)=>s+v*b[k][j],0))));
const point=(m,p)=>m.slice(0,3).map(row=>finite(row[0]*p[0]+row[1]*p[1]+row[2]*p[2]+row[3]));

function bounds(input){
 if(input.nodes.length>256)throw Error("limit");const nodes=new Map();for(const n of input.nodes){if(nodes.has(n.id))throw Error("duplicate");nodes.set(n.id,n);}
 const get=(id,type,count)=>{const n=nodes.get(id);if(!n||n.type!==type||n.args.length!==count)throw Error("reference");return n.args;};
 const coords=(id,type,dim)=>{const a=get(id,type,1)[0];if(!Array.isArray(a)||a.length!==dim)throw Error("coordinate");return [...a.map(finite),...(dim===2?[0]:[])];};
 const axis=(id,dim)=>{const a=get(id,`IFCAXIS2PLACEMENT${dim}D`,dim===2?2:3),o=coords(a[0],"IFCCARTESIANPOINT",dim);let x,y,z;if(dim===2){x=norm(a[1]==null?[1,0,0]:coords(a[1],"IFCDIRECTION",2));y=[-x[1],x[0],0];z=[0,0,1];}else{if((a[1]==null)!==(a[2]==null))throw Error("axis");z=norm(a[1]==null?[0,0,1]:coords(a[1],"IFCDIRECTION",3));const h=a[2]==null?(Math.abs(z[0])<0.9?[1,0,0]:[0,1,0]):coords(a[2],"IFCDIRECTION",3);x=norm(sub(h,scale(z,dot(h,z))));y=cross(z,x);}return [0,1,2].map(i=>[x[i],y[i],z[i],o[i]]).concat([[0,0,0,1]]);};
 const placement=id=>{const visited=new Set(),axes=[];while(id!=null){if(visited.has(id)||visited.size===64)throw Error("placement cycle");visited.add(id);const a=get(id,"IFCLOCALPLACEMENT",2);axes.push(axis(a[1],3));id=a[0];}return axes.reverse().reduce((a,b)=>mul(a,b),identity());};
 const context=id=>{const visited=new Set();while(true){if(visited.has(id)||visited.size===64)throw Error("context cycle");visited.add(id);const n=nodes.get(id);if(!n)throw Error("context");if(n.type==="IFCGEOMETRICREPRESENTATIONCONTEXT")return axis(get(id,n.type,6)[4],3);id=get(id,"IFCGEOMETRICREPRESENTATIONSUBCONTEXT",10)[6];}};
 const beam=get(input.beam,"IFCBEAM",9),body=get(input.body,"IFCSHAPEREPRESENTATION",4),solid=get(input.solid,"IFCEXTRUDEDAREASOLID",4),profile=get(input.profile,"IFCRECTANGLEPROFILEDEF",5);
 if(solid[0]!==input.profile||profile[0]!=="AREA"||body[1]!=="Body"||body[2]!=="SweptSolid"||body[3].length!==1||body[3][0]!==input.solid)throw Error("shape");
 const transform=mul(mul(context(body[0]),beam[5]==null?identity():placement(beam[5])),solid[1]==null?identity():axis(solid[1],3)),pa=profile[2]==null?identity():axis(profile[2],2),direction=norm(coords(solid[2],"IFCDIRECTION",3));
 if(Math.abs(direction[2])<1e-12||![input.length,input.width,input.height].every(v=>Number.isFinite(v)&&v>0))throw Error("dimension");
 const x=input.width/2,y=input.height/2;if(x===0||y===0)throw Error("underflow");const corners=[];for(let i=0;i<4;i++){const p=point(pa,[(i^(i>>1))&1?x:-x,i&2?y:-y,0]);corners[i]=point(transform,p);corners[i+4]=point(transform,add(p,scale(direction,input.length)));}
 for(let i=0;i<8;i++)for(let j=0;j<i;j++)if(corners[i].every((v,k)=>v===corners[j][k]))throw Error("collapsed");
 for(const [a,b,c] of [[0,1,2],[4,5,6],[0,1,4],[1,2,5],[2,3,6],[3,0,7]]){const n=cross(norm(sub(corners[b],corners[a])),norm(sub(corners[c],corners[a])));if(!n.some(v=>v!==0))throw Error("normal");}
 return {min:[0,1,2].map(i=>Math.min(...corners.map(p=>p[i]))),max:[0,1,2].map(i=>Math.max(...corners.map(p=>p[i])))};
}
const close=(a,b,tolerance=1e-9)=>a.forEach((v,i)=>assert.ok(Math.abs(v-b[i])<tolerance,JSON.stringify({a,b})));
for(const v of cases){const result=bounds(v);close(result.min,v.expected.min);close(result.max,v.expected.max);const cycle=structuredClone(v);cycle.nodes.find(n=>n.id===8).args[0]=34;assert.throws(()=>bounds(cycle));const duplicate=structuredClone(v);duplicate.nodes.push(duplicate.nodes[0]);assert.throws(()=>bounds(duplicate));const collapsed=structuredClone(v);collapsed.nodes.find(n=>n.id===26).args[0][0]=1e300;assert.throws(()=>bounds(collapsed));}
const axes=JSON.parse(await readFile(new URL("./ifc-native-beam-axis-cases.json",import.meta.url),"utf8"));for(const row of axes){const v=structuredClone(cases[0]),axis=v.nodes.find(n=>n.id===32);axis.args[1]=row.axis;axis.args[2]=row.refDirection;if(row.accepted)assert.doesNotThrow(()=>bounds(v));else assert.throws(()=>bounds(v));}

if(process.env.IFC_AFFINE_ONLY==="1"){console.log(JSON.stringify({analytic:bounds(cases[0]),negativeCases:3}));process.exit(0);}
const web=createRequire(import.meta.url)("./🗑️generated/web-ifc-proof/web-ifc-api-node.js"),api=new web.IfcAPI();await api.Init();const model=api.OpenModel(await readFile(new URL("./🗑️generated/ifc-beam-authored.ifc",import.meta.url)));
try{const v=cases[0],beam=api.GetLine(model,v.beam),placement=api.GetLine(model,beam.ObjectPlacement.value),solid=api.GetLine(model,v.solid),profile=api.GetLine(model,v.profile);assert.equal(placement.expressID,34);assert.deepEqual([solid.Depth.value,profile.XDim.value,profile.YDim.value],[v.length,v.width,v.height]);const mesh=api.GetFlatMesh(model,v.beam);assert.equal(mesh.geometries.size(),1);const part=mesh.geometries.get(0),geo=api.GetGeometry(model,part.geometryExpressID);try{const positions=api.GetVertexArray(geo.GetVertexData(),geo.GetVertexDataSize()),m=part.flatTransformation,min=[Infinity,Infinity,Infinity],max=[-Infinity,-Infinity,-Infinity];for(let i=0;i<positions.length;i+=6){const [x,y,z]=positions.slice(i,i+3),p=[0,1,2].map(n=>m[n+12]+x*m[n]+y*m[n+4]+z*m[n+8]),w=[p[0],-p[2],p[1]];for(let j=0;j<3;j++){min[j]=Math.min(min[j],w[j]);max[j]=Math.max(max[j],w[j]);}}const analytic=bounds(v);close(analytic.min,min,1e-5);close(analytic.max,max,1e-5);console.log(JSON.stringify({analytic,webIfc:{min,max},negativeCases:3}));}finally{geo.delete();}}finally{api.CloseModel(model);api.Dispose();}
