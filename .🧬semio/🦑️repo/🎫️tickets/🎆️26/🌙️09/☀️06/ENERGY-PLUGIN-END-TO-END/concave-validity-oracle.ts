import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import {orient2d} from "robust-predicates";
import {ShapeUtils,Triangle,Vector2,Vector3} from "three";
const read=(name:string)=>JSON.parse(readFileSync(`${import.meta.dir}/${name}`,"utf8"));
const data=read("concave-validity.fixture.json"),valid=new Ajv2020().compile(read("concave-validity.fixture.schema.json"));if(!valid(data))throw Error(JSON.stringify(valid.errors));
for(const row of data.cases){const p=row.vertices as number[][],v=p.map(x=>new Vector3(...x as [number,number,number]));if(row.policy==="accept"){const ring=p.map(x=>new Vector2(x[0],x[1]));const area=ShapeUtils.triangulateShape(ring,[]).reduce((sum,[a,b,c])=>sum+new Triangle(v[a],v[b],v[c]).getArea(),0);if(Math.abs(area-row.area)>1e-10)throw Error(row.id)}else if(row.policy==="reject-crossing"){const [a,b,c,d]=p;const cross=(x:number[],y:number[],z:number[])=>orient2d(x[0],x[1],y[0],y[1],z[0],z[1]);if(!(cross(a,b,c)*cross(a,b,d)<0&&cross(c,d,a)*cross(c,d,b)<0))throw Error(row.id);const area=Math.abs(p.reduce((s,x,i)=>s+x[0]*p[(i+1)%p.length][1]-x[1]*p[(i+1)%p.length][0],0))/2;if(!(area>0))throw Error("expected nonzero algebraic area")}else{const n=v[1].clone().sub(v[0]).cross(v[2].clone().sub(v[0]));if(Math.abs(n.dot(v[3].clone().sub(v[0])))<1e-9)throw Error(row.id)}console.log(`${row.id} PASS`)}
