import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import {orient2d} from "robust-predicates";
import {ShapeUtils,Triangle,Vector2,Vector3} from "three";
const read=(name:string)=>JSON.parse(readFileSync(`${import.meta.dir}/${name}`,"utf8"));
const data=read("concave-integration.fixture.json"), validate=new Ajv2020().compile(read("concave-integration.fixture.schema.json"));
if(!validate(data)) throw Error(JSON.stringify(validate.errors));
type Point=[number,number];
const side=(a:Point,b:Point,c:Point)=>Math.sign(orient2d(...a,...b,...c));
const on=(a:Point,b:Point,p:Point)=>side(a,b,p)===0&&p[0]>=Math.min(a[0],b[0])&&p[0]<=Math.max(a[0],b[0])&&p[1]>=Math.min(a[1],b[1])&&p[1]<=Math.max(a[1],b[1]);
const intersects=(a:Point,b:Point,c:Point,d:Point)=>{const [u,v,w,x]=[side(a,b,c),side(a,b,d),side(c,d,a),side(c,d,b)];return (u*v<0&&w*x<0)||on(a,b,c)||on(a,b,d)||on(c,d,a)||on(c,d,b)};
function invalid(p:Point[]){for(let i=0;i<p.length;i++){const a=p[i],b=p[(i+1)%p.length];if(a[0]===b[0]&&a[1]===b[1])return true;for(let j=i+1;j<p.length;j++){const c=p[j],d=p[(j+1)%p.length],adjacent=j===i+1||(i===0&&j===p.length-1);if(adjacent){const [x,y,z]=j===i+1?[a,b,d]:[c,d,b];if(side(x,y,z)===0&&(x[0]-y[0])*(z[0]-y[0])+(x[1]-y[1])*(z[1]-y[1])>0)return true}else if(intersects(a,b,c,d))return true}}return false}
for(const row of data.cases){
 const vertices=(row.vertices as number[][]).map(p=>new Vector3(p[0],p[1],p[2])), origin=vertices[0], normal=vertices[1].clone().sub(origin).cross(vertices[2].clone().sub(origin));
 if(normal.length()===0){normal.copy(vertices[2].clone().sub(origin).cross(vertices[3].clone().sub(origin)))} normal.normalize();
 const warped=vertices.some(p=>Math.abs(p.clone().sub(origin).dot(normal))>1e-8);
 if(row.policy==="reject-nonplanar"){if(!warped)throw Error(row.id);console.log(row.id,"PASS");continue}
 const axis=[Math.abs(normal.x),Math.abs(normal.y),Math.abs(normal.z)].indexOf(Math.max(Math.abs(normal.x),Math.abs(normal.y),Math.abs(normal.z)));
 const p:Point[]=vertices.map(v=>axis===0?[v.y-origin.y,v.z-origin.z]:axis===1?[v.x-origin.x,v.z-origin.z]:[v.x-origin.x,v.y-origin.y]);
 if(row.policy==="reject-topology"){if(!invalid(p))throw Error(row.id);console.log(row.id,"PASS");continue}
 for(let shift=0;shift<p.length;shift++) for(const reversed of [false,true]){let indices=p.map((_,i)=>(i+shift)%p.length);if(reversed)indices=indices.reverse();const projected=indices.map(i=>new Vector2(...p[i])), triangles=ShapeUtils.triangulateShape(projected,[]);const area=triangles.reduce((sum,[a,b,c])=>sum+new Triangle(vertices[indices[a]],vertices[indices[b]],vertices[indices[c]]).getArea(),0);if(invalid(indices.map(i=>p[i]))||Math.abs(area-row.area)>1e-10)throw Error(row.id)}
 console.log(row.id,"PASS")
}
