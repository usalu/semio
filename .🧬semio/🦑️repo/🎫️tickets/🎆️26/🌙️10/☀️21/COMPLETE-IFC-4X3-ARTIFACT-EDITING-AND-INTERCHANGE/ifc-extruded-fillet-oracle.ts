import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {join} from "node:path";
import {text} from "./ifc-extruded-type-fixture.ts";
const root=join(import.meta.dirname,"🗑️generated","web-ifc-proof");assert.equal((await Bun.file(join(root,"package.json")).json()).version,"0.0.81");
const web=createRequire(join(root,"package.json"))(join(root,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();const model=api.OpenModel(new TextEncoder().encode(text));
try{assert.equal(api.GetModelSchema(model),"IFC4X3_ADD2");const pieces=api.GetFlatMesh(model,210).geometries;assert.equal(pieces.size(),1);const piece=pieces.get(0),mesh=api.GetGeometry(model,piece.geometryExpressID),points:number[][]=[];try{const v=api.GetVertexArray(mesh.GetVertexData(),mesh.GetVertexDataSize()),indices=api.GetIndexArray(mesh.GetIndexData(),mesh.GetIndexDataSize()),m=piece.flatTransformation;for(let i=0;i<v.length;i+=6)points.push([0,1,2].map(a=>m[a]*v[i]+m[a+4]*v[i+1]+m[a+8]*v[i+2]+m[a+12]));const bounds=[0,1,2].map(a=>[Math.min(...points.map(p=>p[a]!)),Math.max(...points.map(p=>p[a]!))]);let volume=0;for(let i=0;i<indices.length;i+=3){const [a,b,c]=[points[indices[i]],points[indices[i+1]],points[indices[i+2]]];volume+=(a![0]!*(b![1]!*c![2]!-b![2]!*c![1]!)+a![1]!*(b![2]!*c![0]!-b![0]!*c![2]!)+a![2]!*(b![0]!*c![1]!-b![1]!*c![0]!))/6;}const crossSection=new Map<string,number[]>();for(const point of points){if(Math.abs(point[1]!)>1e-8)continue;const section=[point[0]!,point[2]!];crossSection.set(section.map(v=>v.toFixed(7)).join(","),section);}
const h=.2,b=.1,tw=.0056,tf=.0085,r=.012,length=2,base=length*(2*b*tf+(h-2*tf)*tw),chamfer=base+2*length*r*r,rounded=base+4*length*r*r*(1-Math.PI/4);
const tolerance=1e-7,xInner=h/2-tf-r,xOuter=h/2-tf,yInner=tw/2,yOuter=tw/2+r;
const absSection=[...crossSection.values()].map(point=>point.map(Math.abs));
const has=(x:number,y:number)=>absSection.some(p=>Math.abs(p[0]!-x)<tolerance&&Math.abs(p[1]!-y)<tolerance);
const interior=absSection.filter(([x,y])=>x!>xInner+tolerance&&x!<xOuter-tolerance&&y!>yInner+tolerance&&y!<yOuter-tolerance);
assert.equal(crossSection.size,16);
assert.ok(has(xInner,yInner)&&has(xOuter,yOuter),"corner tangent endpoints");
assert.equal(interior.length,0);
assert.ok(Math.abs(Math.abs(volume)-chamfer)<1e-9);
console.log(JSON.stringify({webIfcVolume:Math.abs(volume),analyticStraight:base,analyticChamfer:chamfer,analyticCircularFillet:rounded,sectionVertices:crossSection.size,interiorFilletVertices:interior.length,triangles:indices.length/3}));}finally{mesh.delete();}}finally{api.CloseModel(model);api.Dispose();}
