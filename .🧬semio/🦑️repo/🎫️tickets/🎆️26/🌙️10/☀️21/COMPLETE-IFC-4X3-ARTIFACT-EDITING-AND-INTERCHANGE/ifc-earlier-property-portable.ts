import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {dirname,relative,resolve,sep} from "node:path";
import {path as app,source as appSource,preimage as appHash} from "./ifc-earlier-property-app-shadow.ts";
import {path as edition,source as editionSource} from "./ifc-earlier-property-session-shadow.ts";
import {updates as workerUpdates,pins as workerPins} from "./ifc-earlier-property-worker-shadow.ts";
const ticket=import.meta.dirname,proto=dirname(app),base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🔎️details/✏️edit");
const files={
 query:{ticket:"ifc-earlier-property-query.ts",sha:"fe43de6077d222710340cd045aadcfaaad113d144facd25f52eb9077fcc99609",target:resolve(base,"earlier_property_query.ts")},
 gate:{ticket:"ifc-earlier-property-gate.ts",sha:"f0486f756be1f4baceeadd89ee7a60cdb8e63200782ec0af045492d1a8563305",target:resolve(proto,"earlier-property-gate.ts")},
 panel:{ticket:"ifc-earlier-property-panel.ts",sha:"f2f2a6031f67ab073c33b7457412e9f5ffbc578f9fc1c4610e03a7f26db514d8",target:resolve(proto,"earlier-property-panel.ts")}
} as const;
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
const replace=(s:string,before:string,after:string)=>{if(s.split(before).length!==2)throw Error("portable import anchor: "+before);return s.replace(before,after);};
const link=(from:string,to:string)=>{let p=relative(dirname(from),to).split(sep).join("/");return p.startsWith(".")?p:"./"+p;};
const read=(key:keyof typeof files)=>{const f=files[key],s=readFileSync(resolve(ticket,f.ticket),"utf8");if(hash(s)!==f.sha)throw Error("ticket input changed: "+f.ticket);if(existsSync(f.target))throw Error("portable target already exists: "+f.target);return s;};
const query=read("query"),gate=read("gate"),panel=read("panel");
export const updates=new Map(workerUpdates);
for(const [file,text] of updates){if(file.endsWith("/name-owner.ts"))updates.set(file,replace(text,JSON.stringify(resolve(ticket,files.query.ticket)),JSON.stringify(link(file,files.query.target))));}
let next=replace(appSource,JSON.stringify(resolve(ticket,files.panel.ticket)),JSON.stringify(link(app,files.panel.target)));
updates.set(app,next);
next=replace(editionSource,JSON.stringify(resolve(ticket,files.gate.ticket)),JSON.stringify(link(edition,files.gate.target)));
next=replace(next,JSON.stringify(resolve(ticket,files.query.ticket)),JSON.stringify(link(edition,files.query.target)));
updates.set(edition,next);
updates.set(files.query.target,query);updates.set(files.gate.target,gate);updates.set(files.panel.target,panel);
const old=new Map<string,string|null>([[app,appHash],[edition,"fc1b5cd0c180d3682ac11640d1d32cd691bb8401da35350dc1205be2f96f4941"]]);
for(const [file,sha] of Object.entries(workerPins))old.set(resolve(file),sha);
for(const f of Object.values(files))old.set(f.target,null);
export const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file).split(sep).join("/"),before:old.get(file),after:hash(text),bytes:Buffer.byteLength(text)}));
if(plan.some(item=>item.before===undefined))throw Error("missing preimage");
