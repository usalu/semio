import fs from "node:fs";
import path from "node:path";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
const ticket=path.dirname(fileURLToPath(import.meta.url));
const file=path.join(process.cwd(),"✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json");
const r=JSON.parse(fs.readFileSync(file)).ramps["rp-entry"], p=r.path.map(x=>[x.point.x,x.point.y]);
const len=(a,b)=>Math.hypot(b[0]-a[0],b[1]-a[1]),l0=len(p[0],p[1]),l1=len(p[1],p[2]),total=l0+l1;
const flats=[[0,Math.min(r.landing_start,total)],[Math.max(l0-r.landing_turn/2,0),Math.min(l0+r.landing_turn/2,total)],[Math.max(total-r.landing_end,0),total]];
const flights=[[flats[0][1],flats[1][0]],[flats[1][1],flats[2][0]]],run=flights.reduce((n,[a,b])=>n+b-a,0),rise=r.top.Unconnected.height,base=r.base_offset;
const at=s=>{let i=s<l0?0:1,t=i===0?s/l0:(s-l0)/l1;return[p[i][0]+(p[i+1][0]-p[i][0])*t,p[i][1]+(p[i+1][1]-p[i][1])*t]};
const z=s=>base+rise*(flights.reduce((n,[a,b])=>n+Math.max(Math.min(s,b)-a,0),0)/run);
const v=JSON.parse(fs.readFileSync(path.join(ticket,"ground-bay-history.vectors.json"),"utf8"));
for(const {path:name,sha256} of v.captures){let b=fs.readFileSync(path.join(ticket,name));if(createHash("sha256").update(b).digest("hex")!==sha256)throw Error("capture digest");let lines=b.toString().split("\n"),get=id=>[...lines.find(x=>x.startsWith("#"+id+"=")).matchAll(/\((-?\d+(?:\.\d*)?),(-?\d+(?:\.\d*)?),(-?\d+(?:\.\d*)?)\)/g)].map(m=>m.slice(1).map(Number));let checks=[[2127,[[0,3,flights[0][0]],[1,2,flights[0][1]]]],[2133,[[0,3,flights[1][0]],[1,2,flights[1][1]]]],[2139,[[0,3,flats[0][0]],[1,2,flats[0][1]]]],[2145,[[0,3,flats[1][0]],[1,2,l0],[8,9,flats[1][1]]]],[2151,[[0,3,flats[2][0]],[1,2,flats[2][1]]]]];let ok=true;for(const [id,pairs] of checks){let pts=get(id);for(const [a,b,s] of pairs){let midpoint=[(pts[a][0]+pts[b][0])/2,(pts[a][1]+pts[b][1])/2],want=at(s);if(midpoint.some((x,i)=>Math.abs(x-want[i])>1e-8)||Math.abs(pts[a][2]-z(s))>1e-8||Math.abs(pts[b][2]-z(s))>1e-8)ok=false}}console.log(name,"flights",flights,"landings",flats,"station match",ok);if(!ok)process.exitCode=1}
