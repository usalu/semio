import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import {Plane,Vector3} from "three";
const read=(name:string)=>JSON.parse(readFileSync(new URL("./"+name,import.meta.url),"utf8"));
const fixture=read("bestest-fin-geometry.fixture.json"), validate=new Ajv2020({strict:false}).compile(read("bestest-fin-geometry.schema.json"));
if(!validate(fixture))throw Error(JSON.stringify(validate.errors));
for(const row of fixture.cases){
 const host=row.host.map((p:number[])=>new Vector3(...p as [number,number,number])),win=row.window.map((p:number[])=>new Vector3(...p as [number,number,number]));
 let accepted=false;
 if(host.length>=3&&win.length===4&&[...host,...win].every(p=>p.toArray().every(Number.isFinite))){
  const plane=new Plane().setFromCoplanarPoints(host[0],host[1],host[2]), n=plane.normal;
  const u=win[1].clone().sub(win[0]),v=win[3].clone().sub(win[0]),lu=u.length(),lv=v.length();
  const validLengths=[lu,lv,n.length()].every(x=>Number.isFinite(x)&&x>0);
  if(validLengths){
   const un=u.clone().normalize(),vn=v.clone().normalize(),residual=win[2].clone().sub(win[0]).sub(u).sub(v).length();
   accepted=host.every(p=>Number.isFinite(plane.distanceToPoint(p))&&Math.abs(plane.distanceToPoint(p))<=1e-3)&&win.every(p=>Number.isFinite(plane.distanceToPoint(p))&&Math.abs(plane.distanceToPoint(p))<=1e-3)&&Math.abs(un.z)<=1e-9&&Math.abs(1-vn.z)<=1e-9&&Math.abs(n.z)<=1e-9&&Math.abs(un.dot(vn))<=1e-9&&Number.isFinite(residual)&&residual<=1e-9*Math.max(lu,lv,1);
  }
 }
 if(accepted!==row.accepted)throw Error(row.id+" classification mismatch");
 console.log(row.id,"PASS");
}
