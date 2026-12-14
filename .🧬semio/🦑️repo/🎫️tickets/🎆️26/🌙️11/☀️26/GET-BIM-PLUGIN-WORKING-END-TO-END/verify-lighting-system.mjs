// 🌀️ Check authored tray identities and exact IFC type rows in both witnesses.
import fs from "node:fs";
import path from "node:path";
import {fileURLToPath} from "node:url";
const ticket=path.dirname(fileURLToPath(import.meta.url));
const h=JSON.parse(fs.readFileSync(JSON.parse(fs.readFileSync(path.join(ticket,"remaining-ceiling-vectors.json"))).source));
const captures=JSON.parse(fs.readFileSync(path.join(ticket,"ground-bay-history.vectors.json"))).captures;
const row=h.mep_elements["mep-tray-living"],{width,height}=row.shape.Tray;
const label=[width,height].map(v=>{let mm=v*1000;return Math.abs(mm-Math.round(mm))<1e-6?String(Math.round(mm)):mm.toFixed(1)}).join("x");
const key="mep-type:tray:"+label,name="Tray "+label,mask=(1n<<64n)-1n;
function fnv(s,v){for(const x of new TextEncoder().encode(s))v=((v^BigInt(x))*0x100000001b3n)&mask;return v}
function mix(v){v=((v^(v>>30n))*0xbf58476d1ce4e5b9n)&mask;v=((v^(v>>27n))*0x94d049bb133111ebn)&mask;return v^(v>>31n)}
function guid(s){let h=mix(fnv(s,0xcbf29ce484222325n)),rot=((h<<17n)&mask)|(h>>47n),l=mix(fnv(s,0x84222325cbf29ce4n)^rot),x=(h<<64n)|l,a="0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_$",r="";for(let i=0;i<22;i++){r=a[Number(x&63n)]+r;x>>=6n}return r}
const ids=[guid("IFCDISTRIBUTIONSYSTEM:system:lighting"),guid("IFCRELASSIGNSTOGROUP:system:lighting"),guid("IFCRELSERVICESBUILDINGS:system:lighting")];
const trayMembers=Object.entries(h.mep_elements).filter(([_,x])=>x.system==="Lighting").sort();
const terminalMembers=Object.entries(h.components).filter(([_,x])=>x.system==="Lighting").sort();
if(JSON.stringify(trayMembers.map(x=>x[0]))!==JSON.stringify(["mep-tray-living"]) || JSON.stringify(terminalMembers.map(x=>x[0]))!==JSON.stringify(["cmp-lamp-1","cmp-lamp-2"]))throw Error("Lighting cohort changed");
const storeys=[...trayMembers,...terminalMembers].map(([_,x])=>x.storey),buildings=storeys.map(x=>h.storeys[x].building);
if(new Set(storeys).size!==1 || new Set(buildings).size!==1 || !h.buildings[buildings[0]])throw Error("Lighting building changed");
for(const cap of captures){const lines=fs.readFileSync(path.join(ticket,cap.path),"utf8").split("\n"),line=id=>lines.find(x=>x.startsWith("#"+id+"="));const expected=[[2319,"#2319=IFCDISTRIBUTIONSYSTEM('"+ids[0]+"',$,'Lighting',$,'Lighting',$,.LIGHTING.);"],[2320,"#2320=IFCRELASSIGNSTOGROUP('"+ids[1]+"',$,$,$,(#2315,#2266,#2274),$,#2319);"],[2321,"#2321=IFCRELSERVICESBUILDINGS('"+ids[2]+"',$,$,$,#2319,(#479));"]];for(const [id,value] of expected)if(line(id)!==value)throw Error(cap.path+" row "+id);console.log(cap.path,"Lighting system rows verified");}
