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
const ids=[guid("IFCCABLECARRIERSEGMENT:mep-tray-living"),guid("IFCPROPERTYSET:"+key+":authoring"),guid("IFCCABLECARRIERSEGMENTTYPE:"+key)];
for(const cap of captures){const lines=fs.readFileSync(path.join(ticket,cap.path),"utf8").split("\n"),line=id=>lines.find(x=>x.startsWith("#"+id+"="));
const expected=[
[2315,"#2315=IFCCABLECARRIERSEGMENT('"+ids[0]+"',$,'"+row.name+"',$,$,#2314,#2313,'mep-tray-living',$);"],
[2316,"#2316=IFCPROPERTYSINGLEVALUE('Shape',$,IFCLABEL('"+JSON.stringify(row.shape)+"'),$);"],
[2317,"#2317=IFCPROPERTYSET('"+ids[1]+"',$,'Semio_Authoring',$,(#2316));"],
[2318,"#2318=IFCCABLECARRIERSEGMENTTYPE('"+ids[2]+"',$,'"+name+"',$,$,(#2317),$,'"+key+"',$,.CABLETRAYSEGMENT.);"]
];
for(const [id,value] of expected)if(line(id)!==value)throw Error(cap.path+" row "+id+" differs: "+line(id));
console.log(cap.path,"tray occurrence and authoring/type rows verified");}
