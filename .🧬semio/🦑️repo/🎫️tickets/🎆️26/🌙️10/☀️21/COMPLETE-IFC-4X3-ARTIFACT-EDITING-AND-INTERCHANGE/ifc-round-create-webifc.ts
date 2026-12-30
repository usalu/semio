import {readFile} from 'node:fs/promises';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';
const pkg=resolve(import.meta.dirname,'🗑️generated/web-ifc-proof'),web=createRequire(resolve(pkg,'package.json'))(resolve(pkg,'web-ifc-api-node.js')),api=new web.IfcAPI();await api.Init();
const bytes=await readFile(resolve(import.meta.dirname,process.argv[2]??'🗑️generated/ifc-round-column-create.ifc')),model=api.OpenModel(bytes);
try{const ids=api.GetLineIDsWithType(model,web.IFCCOLUMN),product=ids.get(0),pieces=api.GetFlatMesh(model,product).geometries;let volume=0,triangles=0;for(let j=0;j<pieces.size();j++){const piece=pieces.get(j),mesh=api.GetGeometry(model,piece.geometryExpressID),m=piece.flatTransformation;try{const data=api.GetVertexArray(mesh.GetVertexData(),mesh.GetVertexDataSize()),indices=api.GetIndexArray(mesh.GetIndexData(),mesh.GetIndexDataSize()),points:number[][]=[];for(let i=0;i<data.length;i+=6)points.push([0,1,2].map(axis=>m[axis]*data[i]+m[axis+4]*data[i+1]+m[axis+8]*data[i+2]+m[axis+12]));for(let i=0;i<indices.length;i+=3){const [a,b,c]=[points[indices[i]]!,points[indices[i+1]]!,points[indices[i+2]]!];volume+=(a[0]!*(b[1]!*c[2]!-b[2]!*c[1]!)+a[1]!*(b[2]!*c[0]!-b[0]!*c[2]!)+a[2]!*(b[0]!*c[1]!-b[1]!*c[0]!))/6;}triangles+=indices.length/3;}finally{mesh.delete();}}
 const chord=11/2*Math.sin(2*Math.PI/11)*.2*.2*3;assert.equal(triangles,40);assert.ok(Math.abs(Math.abs(volume)-chord)<1e-6);
 console.log(JSON.stringify({version:'0.0.81',sha256:createHash('sha256').update(bytes).digest('hex'),product,triangles,volume:Math.abs(volume),ideal:Math.PI*.2*.2*3}));}
finally{api.CloseModel(model);api.Dispose();}
