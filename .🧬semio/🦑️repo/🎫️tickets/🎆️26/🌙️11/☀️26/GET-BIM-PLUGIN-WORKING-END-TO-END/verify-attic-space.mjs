// 🏠️ Check the first bounded attic room against its four authored wall faces.
import fs from "node:fs";
import path from "node:path";
import {fileURLToPath} from "node:url";
const ticket=path.dirname(fileURLToPath(import.meta.url));
const h=JSON.parse(fs.readFileSync(JSON.parse(fs.readFileSync(path.join(ticket,"remaining-ceiling-vectors.json"))).source));
const captures=JSON.parse(fs.readFileSync(path.join(ticket,"ground-bay-history.vectors.json"))).captures;
const room=h.spaces["sp-a1"],own=h.storeys[room.storey],seed=room.boundary.Bounded.seed;
const walls=Object.values(h.walls).filter(w=>w.storey===room.storey);
if(walls.length!==4||Object.values(h.curtain_walls).some(x=>x.storey===room.storey)||Object.values(h.ceilings).some(x=>x.storey===room.storey)||Object.values(h.columns).some(x=>x.storey===room.storey)||Object.values(h.storeys).some(x=>x.building===own.building&&x.level>own.level))throw Error("unsupported attic arrangement");
const side={};
for(const w of walls){if(!w.axis.Line||w.location!=="Center")throw Error("unsupported wall");
 const a=w.axis.Line.start,b=w.axis.Line.end,thickness=h.wall_types[w.wall_type].layers.reduce((v,r)=>v+r.thickness,0),half=thickness/2;
 if(a.y===b.y&&b.x>a.x)side.s=a.y+half;
 else if(a.x===b.x&&b.y>a.y)side.e=a.x-half;
 else if(a.y===b.y&&b.x<a.x)side.n=a.y-half;
 else if(a.x===b.x&&b.y<a.y)side.w=a.x+half;
 else throw Error("wall orientation");
}
if(!(seed.x>side.w&&seed.x<side.e&&seed.y>side.s&&seed.y<side.n))throw Error("seed");
const ring=[[side.w,side.n],[side.w,side.s],[side.e,side.s],[side.e,side.n]];
const floors=Object.values(h.storeys).filter(x=>x.building===own.building&&x.level>=0&&x.level<own.level).reduce((n,x)=>n+x.height,0);
for(const cap of captures){const lines=fs.readFileSync(path.join(ticket,cap.path),"utf8").split("\n"),line=id=>lines.find(x=>x.startsWith("#"+id+"="));
 const curve=line(2323),ids=Array.from(curve.matchAll(/#(\d+)/g),m=>Number(m[1])).slice(1);
 if(ids.length!==5||ids[0]!==ids[4])throw Error("room loop");
 for(let i=0;i<4;i++){let vals=Array.from(line(ids[i]).slice(line(ids[i]).indexOf("((")).matchAll(/-?\d+(?:\.\d*)?/g),m=>Number(m[0]));if(vals.length!==2||vals.some((v,j)=>Math.abs(v-ring[i][j])>1e-9))throw Error("room point "+i)}
 if(!line(2325).endsWith(","+own.height+");")||!line(2328).endsWith(","+floors+");"))throw Error("room height or floor");
 console.log(cap.path,"source-derived four corners, height and floor verified");}
