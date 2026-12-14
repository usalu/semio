import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
const ticket=path.dirname(fileURLToPath(import.meta.url));
const file=path.join(process.cwd(),"✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json");
const a=JSON.parse(fs.readFileSync(file)).railings["rl-main"], pathPoints=a.path.map(q=>[q.x,q.y]), posts=[], normals=[];
for(let i=0;i<pathPoints.length-1;i++){let [x,y]=pathPoints[i],[ex,ey]=pathPoints[i+1],dx=ex-x,dy=ey-y,l=Math.hypot(dx,dy),n=Math.max(1,Math.ceil(l/a.post_spacing-1e-9)),angle=Math.atan2(dy,dx);normals.push([-dy/l,dx/l]);for(let j=i===0?0:1;j<=n;j++)posts.push([x+dx*j/n,y+dy*j/n,angle]);}
const points=[],faces=[],push=t=>faces.push(t.map(v=>{let i=points.findIndex(q=>q.every((n,k)=>Math.abs(n-v[k])<1e-9));if(i<0){i=points.length;points.push(v)}return i+1}));
for(const [x,y,angle] of posts){let sin=Math.sin(angle),cos=Math.cos(angle),w=a.post_profile.Rectangle.width/2,d=a.post_profile.Rectangle.depth/2,ring=[[-w,-d],[w,-d],[w,d],[-w,d]].map(([u,v])=>[x+u*cos-v*sin,y+u*sin+v*cos]),pt=(i,z)=>[...ring[i],z],top=a.height-a.profile.Rectangle.depth;for(const [i,j,k] of [[3,0,1],[3,1,2]]){push([pt(i,0),pt(k,0),pt(j,0)]);push([pt(i,top),pt(j,top),pt(k,top)])}for(let i=0;i<4;i++){let j=(i+1)%4;push([pt(i,0),pt(j,0),pt(j,top)]);push([pt(i,0),pt(j,top),pt(i,top)])}}
const sweep=pathPoints.map((q,i)=>{if(i===0)return[q,normals[0],1];if(i===pathPoints.length-1)return[q,normals[normals.length-1],1];let x=normals[i-1],y=normals[i],sum=[x[0]+y[0],x[1]+y[1]],l=Math.hypot(...sum),m=l>1e-9?sum.map(v=>v/l):x;return[q,m,1/Math.max(.2,m[0]*x[0]+m[1]*x[1])]});
let w=a.profile.Rectangle.width,d=a.profile.Rectangle.depth,ring=[[-w/2,-d],[w/2,-d],[w/2,0],[-w/2,0]],at=(s,i)=>{let [q,n,k]=sweep[s],[u,v]=ring[i];return[q[0]+n[0]*(u*k),q[1]+n[1]*(u*k),a.height+v]};
for(const [x,y,z] of [[3,0,1],[3,1,2]]){push([at(0,x),at(0,z),at(0,y)]);push([at(pathPoints.length-1,x),at(pathPoints.length-1,y),at(pathPoints.length-1,z)])}
for(let i=0;i<pathPoints.length-1;i++)for(let j=0;j<4;j++){let k=(j+1)%4,q=[at(i,j),at(i,k),at(i+1,k),at(i+1,j)];push([q[0],q[1],q[2]]);push([q[0],q[2],q[3]])}
const captures=JSON.parse(fs.readFileSync(path.join(ticket,"ground-bay-history.vectors.json"),"utf8")).captures;
for(const {path:name,sha256} of captures){const bytes=fs.readFileSync(path.join(ticket,name));if(createHash("sha256").update(bytes).digest("hex")!==sha256)throw Error(name+" digest changed");let lines=bytes.toString("utf8").split("\n"),p=lines.find(x=>x.startsWith("#2101=")),f=lines.find(x=>x.startsWith("#2102=")),pp=[...p.matchAll(/\((-?\d+(?:\.\d*)?),(-?\d+(?:\.\d*)?),(-?\d+(?:\.\d*)?)\)/g)].map(m=>m.slice(1).map(Number)),ff=[...f.matchAll(/\((\d+),(\d+),(\d+)\)/g)].map(m=>m.slice(1).map(Number));let matched=points.length===pp.length&&points.every((p,i)=>p.every((v,k)=>Math.abs(v-pp[i][k])<1e-8))&&JSON.stringify(faces)===JSON.stringify(ff);console.log(name,posts.length,"posts",points.length,"points",faces.length,"faces","match",matched);if(!matched)process.exitCode=1}
